use cognito_user_dao::enrich_user_data_from_cognito;
use common_lambda::{ApiGatewayProxyResponse, APIGatewayV2ProxyRequestEvent, LambdaError, notfound_response_from_body, successful_response_from_body, unauthorized_response_from_body, unsuccessful_response_from_body};
use entitlement_dao::{entitlements_by_context_and_uuid, is_authorized_for_brand};
use futures::stream::futures_unordered::FuturesUnordered;
use futures::StreamExt;
use lambda_runtime::{Error, LambdaEvent};
use log::{self, error, info};
use serde::{Deserialize, Serialize};
use store_dao::get_store_by_id;
use user_dao::user_by_id_from_db;
use user_dto::User;

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use common_lambda::create_proxy_request_with_path_parameters;
    use lambda_runtime::{Context, LambdaEvent, Service, service_fn};

    use crate::{my_handler, UserWithStore};

    #[tokio::test]
    async fn get_users_by_brand_id_test() {
        let cognito_identity_id = "ap-southeast-1:e6f202a9-d277-4f5e-bf4b-d6d0eaa49690".to_string();
        let brand_id = "87557a59-54fa-4fa8-a9f3-d03bf55d1cb4".to_string();
        let mut path_parameters = HashMap::new();
        path_parameters.insert("brandId".to_string(), brand_id.clone());


        let request = create_proxy_request_with_path_parameters(Some(cognito_identity_id), &path_parameters);

        let mut service = service_fn(my_handler);
        let user_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;

        let users_proxy = user_result.unwrap().to_owned().body.unwrap();
        let users: Vec<UserWithStore> = serde_json::from_str(&users_proxy).unwrap();

        assert_ne!(&users.len(), &0usize);
        for user in users {
            for entitlement in user.user.entitlements {
                if entitlement.entitlement_type == "BRAND_ID" {
                    assert_eq!(entitlement.uuid, brand_id.to_string());
                }
            }
        }
    }

    #[tokio::test]
    async fn get_user_by_brand_id_unauthorized_test() {
        let cognito_identity_id = "ap-southeast-1:e4f3fb63-0aae-40b7-b5bc-a0b89871f7cd".to_string();
        let brand_id = "e2a99213-7ee9-4c0b-9169-b751098d458f".to_string();
        let mut path_parameters = HashMap::new();
        path_parameters.insert("brandId".to_string(), brand_id.clone());

        let request = create_proxy_request_with_path_parameters(Some(cognito_identity_id), &path_parameters);

        let mut service = service_fn(my_handler);
        let user_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;

        let users_proxy = user_result.unwrap().to_owned();
        assert_eq!(&users_proxy.status_code, &403);

    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UserWithStore {
    #[serde(flatten)]
    pub user: User,
    pub store_id: Option<String>,
    pub store_name: Option<String>,
}

pub async fn my_handler(event: LambdaEvent<APIGatewayV2ProxyRequestEvent>) -> Result<ApiGatewayProxyResponse, Error> {
    let (request, c) = event.into_parts();
    let path_parameters = &request.path_parameters.clone();
    let brand_option = path_parameters.get_key_value("brandId");

    if brand_option.is_none() {
        error!("RequestId: {} no path parameter id found", &c.request_id);
        return Ok(unsuccessful_response_from_body(&LambdaError {
            error_message: "no path parameter id found".to_string(),
            error_type: "bad request".to_string(),
            stack_trace: "".to_string(),
        }));
    }
    let brand: String = brand_option.unwrap().1.clone();
    info!("RequestId: {} fetching users by brand with id: {}", c.request_id, &brand);

    let cognito_identity_id_option = request.request_context.identity.cognito_identity_id;
    if cognito_identity_id_option.is_none() {
        error!("RequestId: {} no identity id found to verify claim", &c.request_id);
        return Ok(unauthorized_response_from_body(&LambdaError {
            error_message: "no identity id found to verify claim".to_string(),
            error_type: "identity id from request context".to_string(),
            stack_trace: "".to_string(),
        }));
    }
    let cognito_identity_id = cognito_identity_id_option.unwrap();
    info!("RequestId: {} fetch user with identity_id {}", &c.request_id, &cognito_identity_id);

    let authorized = is_authorized_for_brand(&cognito_identity_id, &brand).await;
    if !authorized {
        error!("RequestId: {} identity id {} is not authorized for space {}", &c.request_id, &cognito_identity_id, &brand);
        return Ok(unauthorized_response_from_body(&LambdaError {
            error_message: "Identity id is not authorized for space".to_string(),
            error_type: "is_authorized_for_space".to_string(),
            stack_trace: "".to_string(),
        }));
    }

    let context = "BRAND_USER_ACCESS".to_string();
    let brand_access_result = entitlements_by_context_and_uuid(&context, &brand).await;

    if let Err(e) = &brand_access_result {
        error!("RequestId: {} Failed to fetch user access for brand with id {}", c.request_id, &brand);
        error!("RequestId: {} Error {}", c.request_id, e.to_string());
        return Ok(unsuccessful_response_from_body(&LambdaError {
            error_message: "Failed to fetch user access for brand with id".to_string(),
            error_type: "entitlements_by_context_and_uuid".to_string(),
            stack_trace: "".to_string(),
        }));
    }
    let brand_users = brand_access_result
        .unwrap_or(vec![])
        .into_iter()
        .map(|e| e.scope_details)
        .into_iter()
        .flatten()
        .map(|user_id|
            async move {
                let user_result = user_by_id_from_db(&user_id).await;
                user_result.unwrap_or(vec![])
            })
        .collect::<FuturesUnordered<_>>()
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .flatten()
        .collect::<Vec<User>>();

    let enriched_brand_users = brand_users
        .into_iter()
        .map(|mut user|
            async move {
                enrich_user_data_from_cognito(&mut user).await
            }
        )
        .collect::<FuturesUnordered<_>>()
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .filter(|ur| ur.is_ok())
        .into_iter()
        .map(|u| u.unwrap())
        .collect::<Vec<User>>();

    let users = enriched_brand_users.into_iter()
        .map(|user| async move {
            let mut store_id = None;
            let mut store_name = None;
            for entitlement in &user.entitlements {
                if entitlement.entitlement_type == "STORE_ID" {
                    let stores = get_store_by_id(&entitlement.uuid).await
                        .unwrap_or(vec![]);
                    store_id = stores.first().map(|s| s.id.to_string());
                    store_name = stores.first().map(|s| s.name.to_string());
                    break;
                }
            }
            UserWithStore {
                user,
                store_id,
                store_name,
            }
        })
        .collect::<FuturesUnordered<_>>()
        .collect::<Vec<UserWithStore>>()
        .await;

    if users.is_empty() {
        error!("RequestId: {} No user found for brand_id {}", c.request_id, &brand);
        return Ok(notfound_response_from_body(&LambdaError {
            error_message: "No user found for brand".to_string(),
            error_type: "".to_string(),
            stack_trace: "".to_string(),
        }));
    }

    let response_body = serde_json::to_string(&users).unwrap();
    let response = successful_response_from_body(&response_body);
    Ok(response)
}