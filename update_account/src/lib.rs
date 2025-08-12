use account_dao::{get_account_by_id, upsert_account};
use common_lambda::{ApiGatewayProxyResponse, APIGatewayV2ProxyRequestEvent, successful_response_from_body};
use lambda_runtime::{Error, LambdaEvent};
use log::{error, info};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use common_lambda::{APIGatewayV2ProxyRequestContext, APIGatewayV2ProxyRequestEvent, request_identity_for_testing};
    use lambda_runtime::{Context, LambdaEvent, Service, service_fn};
    use crate::{decrypt_password, my_handler, RequestBody};

    #[tokio::test]
    async fn my_handler_test() {
        let body = serde_json::to_string(&request_body).unwrap();
        let request = create_proxy_request(&body);

        let mut service = service_fn(my_handler);
        let handler_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;
        assert_eq!(handler_result.is_ok(), true);
    }

    fn create_proxy_request(request_body: &str) -> APIGatewayV2ProxyRequestEvent {
        let identity = request_identity_for_testing();

        let mut headers = HashMap::new();
        headers.insert("Origin".to_string(), "http://localhost:3000/".to_string());

        return APIGatewayV2ProxyRequestEvent {
            resource: None,
            path: None,
            http_method: None,
            headers,
            multi_value_headers: Default::default(),
            query_string_parameters: Default::default(),
            multi_value_query_string_parameters: Default::default(),
            path_parameters: Default::default(),
            stage_variables: Default::default(),
            request_context: APIGatewayV2ProxyRequestContext {
                account_id: None,
                resource_id: None,
                stage: Some("prod".to_string()),
                request_id: None,
                identity,
                resource_path: None,
                authorizer: Default::default(),
                http_method: None,
                apiid: Some("12345667".to_string()),
                connected_at: 0,
                connection_id: Some("Ef3UVfckyQ0CHyA=".to_string()),
                domain_name: None,
                error: None,
                event_type: None,
                extended_request_id: None,
                integration_latency: None,
                message_direction: None,
                request_time: None,
                request_time_epoch: 0,
                route_key: None,
                status: None,
            },
            body: Some((&request_body).parse().unwrap()),
            is_base64_encoded: None,
        };
    }
}
// update account
pub async fn my_handler(event: LambdaEvent<APIGatewayV2ProxyRequestEvent>) -> Result<ApiGatewayProxyResponse, Error> {
    let (request, c) = event.into_parts();
    let body = request.body.unwrap();
    let request_body: RequestBody = serde_json::from_str(&body).unwrap();
    info!("RequestId: {} updateAccount: {}", c.request_id, &request_body.account_id);

    let account_id = &request_body.account_id;

    let account_result = get_account_by_id(&account_id).await;
    if let Err(e) = account_result {
        error!("RequestId: {} Failed to get data for account {}", c.request_id, &account_id);
        error!("RequestId: {} Error {}", c.request_id, e.to_string());
        return Err(Error::from(e.to_string()));
    }

    let account = account_result.unwrap();
    if account.is_none() {
        error!("RequestId: {} Failed to get data for account {}, result is empty", c.request_id, &account_id);
        return Err(Error::from("Account data is not found".to_string()));
    }
    let mut account = account.unwrap();
    account.apollo_key = request_body.apollo_key.to_string();
    account.hubspot_key = request_body.hubspot_key.to_string();
    account.space_name = request_body.name.to_string();

    let upsert_result = upsert_account(&mut account).await;
    if let Err(e) = upsert_result {
        error!("RequestId: {} Failed to update data for account {}", c.request_id, &account_id);
        error!("RequestId: {} Error {}", c.request_id, e.to_string());
        return Err(Error::from(format!("Error: {}", e.to_string())));
    }

    let response_body = build_successful_response(&ResponseBody {
        account_id: account_id.to_string()
    });
    let response = successful_response_from_body(&response_body);
    Ok(response)
}

fn build_successful_response(body: &ResponseBody) -> String {
    serde_json::to_string(&body).unwrap()
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RequestBody {
    pub account_id: String,
    pub name: String,
    pub apollo_key: String,
    pub hubspot_key: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ResponseBody {
    pub account_id: String,
}

