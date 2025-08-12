use entitlement_dao::{entitlements_by_context_and_uuid, is_authorized_for_space};
use futures::stream::futures_unordered::FuturesUnordered;
use futures::StreamExt;
use lambda_runtime::{Error, LambdaEvent};
use log::{self, error, info};
use serde::{Deserialize, Serialize};
use user_dto::User;
use user_dao::user_by_id_from_db;
use cognito_user_dao::enrich_user_data_from_cognito;
use common_lambda::{ApiGatewayProxyResponse, APIGatewayV2ProxyRequestEvent, LambdaError, successful_response_from_body, unauthorized_response_from_body, unsuccessful_response_from_body};
use user_entitlement_dao::role_name_for_user;

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use common_lambda::create_proxy_request_with_path_parameters;
    use crate::{my_handler, UserWithRole};
    use lambda_runtime::{Context, LambdaEvent, Service, service_fn};

    #[tokio::test]
    async fn get_users_by_store_id() {
        let cognito_identity_id = "ap-southeast-1:e4f3fb63-0aae-40b7-b5bc-a0b89871f7cd".to_string();
        let space = "5c92b9d4-8a53-455b-a179-299eee928888".to_string();
        let mut path_parameters = HashMap::new();
        path_parameters.insert("id".to_string(), space.clone());


        let request = create_proxy_request_with_path_parameters(&cognito_identity_id, &path_parameters);
        let mut service = service_fn(my_handler);
        let user_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;

        assert_eq!(&user_result.as_ref().unwrap().status_code, &200);
        let users_proxy =  user_result.unwrap().to_owned().body.unwrap();
        let users: Vec<UserWithRole> = serde_json::from_str(&users_proxy).unwrap();

        dbg!(&users);
        assert_ne!(&users.len(), &0usize);
        for user_with_role in users {
            for entitlement in user_with_role.user.entitlements {
                if entitlement.entitlement_type == "STORE_ID" {
                    assert_eq!(entitlement.uuid, space.to_string());
                }
            }
        }
    }

    #[tokio::test]
    async fn get_users_by_store_id_unauthorized() {
        let cognito_identity_id = "ap-southeast-1:e4f3fb63-0aae-40b7-b5bc-a0b89871f7cd".to_string();
        let space = "88f684ae-3c27-40fc-82b7-6bd02634d44b".to_string();
        let mut path_parameters = HashMap::new();
        path_parameters.insert("id".to_string(), space.clone());


        let request = create_proxy_request_with_path_parameters(&cognito_identity_id, &path_parameters);
        let mut service = service_fn(my_handler);
        let user_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;

        assert_eq!(&user_result.as_ref().unwrap().status_code, &403);
    }

    #[tokio::test]
    async fn get_users_by_old_store_id() {
        let cognito_identity_id = "ap-southeast-1:47f3a369-1f7c-4538-9a8b-79e8b9770bdd".to_string();
        let space = "88f684ae-3c27-40fc-82b7-6bd02634d44b".to_string();
        let mut path_parameters = HashMap::new();
        path_parameters.insert("id".to_string(), space.clone());


        let request = create_proxy_request_with_path_parameters(&cognito_identity_id, &path_parameters);
        let mut service = service_fn(my_handler);
        let user_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;


        let users_proxy =  user_result.unwrap().to_owned().body.unwrap();

        let users: Vec<UserWithRole> = serde_json::from_str(&users_proxy).unwrap();

        dbg!(&users);
        assert_ne!(&users.len(), &0usize);
        for user_with_role in users {
            for entitlement in user_with_role.user.entitlements {
                if entitlement.entitlement_type == "STORE_ID" {
                    assert_eq!(entitlement.uuid, space.to_string());
                }
            }
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UserWithRole {
    #[serde(flatten)]
    pub user: User,
    pub role: String,
}

pub async fn my_handler(event: LambdaEvent<APIGatewayV2ProxyRequestEvent>) -> Result<ApiGatewayProxyResponse, Error> {
    let (request, c) = event.into_parts();
    let path_parameters = &request.path_parameters.clone();
    let space_option = path_parameters.get_key_value("storeId");

    if space_option.is_none() {
        error!("RequestId: {} no path parameter id found", &c.request_id);
        return Ok(unsuccessful_response_from_body(&LambdaError {
            error_message: "no path parameter id found".to_string(),
            error_type: "bad request".to_string(),
            stack_trace: "".to_string(),
        }));
    }
    let space: String = space_option.unwrap().1.clone();
    info!("RequestId: {} fetching users by space with id: {}", c.request_id, &space);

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

    let authorized = is_authorized_for_space(&cognito_identity_id, &space).await;
    if !authorized {
        error!("RequestId: {} identity id {} is not authorized for space {}", &c.request_id, &cognito_identity_id, &space);
        return Ok(unauthorized_response_from_body(&LambdaError {
            error_message: "Identity id is not authorized for space".to_string(),
            error_type: "is_authorized_for_space".to_string(),
            stack_trace: "".to_string(),
        }));
    }

    let context = "SPACE_USER_ACCESS".to_string();
    let space_access_result = entitlements_by_context_and_uuid(&context, &space).await;
    if let Err(e) = &space_access_result {
        error!("RequestId: {} Failed to user access for space with id {}", c.request_id, &space);
        error!("RequestId: {} Error {}", c.request_id, e.to_string());
        return Err(Error::from("Generic error"));
    }
    let space_users = space_access_result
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

    let enriched_space_users = space_users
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

    let users_with_role = enriched_space_users
        .into_iter()
        .map(|user| async move {
            let role_result = role_name_for_user(&user.id).await;
            UserWithRole {
                user,
                role: role_result.unwrap_or("undefined".to_string()),
            }
        })
        .collect::<FuturesUnordered<_>>()
        .collect::<Vec<UserWithRole>>()
        .await;

    if users_with_role.is_empty() {
        error!("RequestId: {} Unable to retrieve users by space id {}", c.request_id, &space);
        return Err(Error::from("Element not found"));
    }

    let response_body = serde_json::to_string(&users_with_role).unwrap();
    let response = successful_response_from_body(&response_body);
    Ok(response)

}

