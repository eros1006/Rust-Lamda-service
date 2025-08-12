use brand_dao::get_brands_by_id;
use lambda_runtime::{Error, LambdaEvent};
use log::{self, error, info};

use user_dto::User;
use user_dao::user_by_id_from_db;
use cognito_user_dao::enrich_user_data_from_cognito;
use common_lambda::{ApiGatewayProxyResponse, APIGatewayV2ProxyRequestEvent, LambdaError, notfound_response_from_body, successful_response_from_body, unauthorized_response_from_body, unsuccessful_response_from_body};
use entitlement_dao::entitlements_by_uuid_and_context;
use serde::{Serialize, Deserialize};

#[cfg(test)]
mod tests {
    use common_lambda::create_proxy_request;
    use crate::{my_handler, UserWithDomain};
    use lambda_runtime::{Context, LambdaEvent, Service, service_fn};

    #[tokio::test]
    async fn get_user_by_id_test() {
        let user_id = "ap-southeast-1:e6f202a9-d277-4f5e-bf4b-d6d0eaa49690".to_string();
        let proxy_request = create_proxy_request(Some(user_id.clone()), "");

        let mut service = service_fn(my_handler);
        let user_result = service.call(
            LambdaEvent::new(proxy_request, Context::default())
        )
            .await;

        let user_proxy = user_result.unwrap().to_owned().body.unwrap();
        let user: UserWithDomain = serde_json::from_str(&user_proxy).unwrap();

        assert_eq!(&user.user.id, &user_id);
        assert_eq!(&user.domain, &"chimmi-storiez.inspify.com".to_string());
    }

    #[tokio::test]
    async fn get_user_by_id_existing_test() {
        let user_id = "ap-southeast-1:8b2b41f9-c2b7-45e5-8e8d-a323d6877e3d".to_string();
        let proxy_request = create_proxy_request(Some(user_id.clone()), "");

        let mut service = service_fn(my_handler);
        let user_result = service.call(
            LambdaEvent::new(proxy_request, Context::default())
        )
            .await;

        let user_proxy = user_result.unwrap().to_owned().body.unwrap();
        let user: UserWithDomain = serde_json::from_str(&user_proxy).unwrap();

        assert_eq!(&user.user.id, &user_id);
        assert_eq!(&user.domain, &"".to_string());
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UserWithDomain {
    #[serde(flatten)]
    pub user: User,
    pub domain: String,
}

pub async fn my_handler(event: LambdaEvent<APIGatewayV2ProxyRequestEvent>) -> Result<ApiGatewayProxyResponse, Error> {
    let (request, c) = event.into_parts();

    let cognito_identity_id_option = request.request_context.identity.cognito_identity_id;
    if cognito_identity_id_option.is_none() {
        return Ok(unauthorized_response_from_body(&LambdaError {
            error_message: "no identity id found to verify claim".to_string(),
            error_type: "identity id from request context".to_string(),
            stack_trace: String::default(),
        }));
    }

    let decoded_user_id = cognito_identity_id_option.unwrap();
    info!("RequestId: {} fetching user by id: {}", c.request_id, decoded_user_id);
    let user_result = user_by_id_from_db(&decoded_user_id).await;
    if let Err(e) = user_result {
        error!("RequestId: {} Failed to retrieve user with id {}", c.request_id, &decoded_user_id);
        error!("RequestId: {} Error {}", c.request_id, e);
        return Ok(unsuccessful_response_from_body(&LambdaError {
            error_message: "Failed to retrieve user with id".to_string(),
            error_type: "user_by_id_from_db".to_string(),
            stack_trace: e.to_string(),
        }));
    }
    if user_result.as_ref().unwrap().is_empty() {
        info!("RequestId: {} No user found for user_id with id {}", c.request_id, &decoded_user_id);
        return Ok(notfound_response_from_body(&LambdaError {
            error_message: "Failed to retrieve user with id".to_string(),
            error_type: "user_by_id_from_db".to_string(),
            stack_trace: String::default(),
        }));
    }

    let domain = brand_domain_by_user_id(&decoded_user_id).await;

    let mut user = user_result.as_ref().unwrap().first().unwrap().to_owned();
    let user_enrichment_result = enrich_user_data_from_cognito(&mut user).await;
    if let Err(_) = user_enrichment_result {
        error!("RequestId: {} failed to enrich user object", c.request_id);
    } else {
        user = user_enrichment_result.unwrap();
    }

    let response_body = serde_json::to_string(&UserWithDomain {
        user,
        domain,
    }).unwrap();
    let response = successful_response_from_body(&response_body);
    Ok(response)
}


async fn brand_domain_by_user_id(user_id: &String) -> String {
    let context = "USER_BRAND_ACCESS".to_string();
    let entitlements_results = entitlements_by_uuid_and_context(&user_id, &context).await;
    let entitlements = entitlements_results.unwrap_or(vec![]);
    let user_brand_option = if entitlements.is_empty() || entitlements.first().unwrap().scope_details.is_empty() || entitlements.first().unwrap().scope_details.first().is_none() {
        None
    } else {
        entitlements.first().unwrap().scope_details.first()
    };
    if user_brand_option.is_none() {
        return String::default();
    }

    let user_brand = user_brand_option.unwrap().clone();
    let brand_result = get_brands_by_id(&user_brand.clone()).await;
    if brand_result.as_ref().is_err() || brand_result.as_ref().unwrap().is_empty() || brand_result.as_ref().unwrap().first().is_none() {
        return String::default();
    }

    let brand = brand_result.as_ref().unwrap().first().unwrap().clone();
    return brand.brand_url.clone();
}