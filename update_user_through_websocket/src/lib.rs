use std::collections::HashMap;

use chat_websocket_connection_dao::send_message_to_websocket;
use chrono::{Utc, SecondsFormat};
use common_lambda::{ApiGatewayProxyResponse, APIGatewayV2ProxyRequestEvent};
use lambda_runtime::{Context, Error};
use log::{self, error, info};
use serde::{Deserialize, Serialize};
use user_dao::{upsert_user};
use user_dto::User;

const WEBSOCKET: &'static str = "p77p1t3fnk.execute-api.ap-southeast-1.amazonaws.com";
const STAGE: &'static str = "prod";

#[cfg(test)]
mod tests {
    use common_lambda::{APIGatewayV2ProxyRequestContext, APIGatewayV2ProxyRequestEvent, request_identity_for_testing};
    use lambda_runtime::Context;

    use crate::my_handler;

    #[tokio::test]
    async fn update_user_test() {
        let identity = request_identity_for_testing();
        let request_body = r#"{
                "requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5",
                "action": "updateUser",
                "user": {"id":"abcd132542652","alias":"","email":"","enabled":0,"first_name":"FIRST_NAME","last_name":"","full_name":"","user_name":"","searchText":"SEARCH_TEXT","statusText":"","rating":0,"gender":"","mobilePhoneCountryCode":"","mobileNumber":"","userType":"web","entitlements":[],"createdAt":"2021-07-10T12:09:33.248172054+00:00","modifiedAt":""}
           }"#;
        let proxy_request = APIGatewayV2ProxyRequestEvent {
            resource: None,
            path: None,
            http_method: None,
            headers: Default::default(),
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
                connection_id: Some("CQTHTchoSQ0CF_Q=".to_string()),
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
        let update_user_result = my_handler(proxy_request, Context::default()).await;
        assert_eq!(update_user_result.as_ref().is_ok(), true);
    }
}

pub async fn my_handler(proxy_request: APIGatewayV2ProxyRequestEvent, c: Context) -> Result<ApiGatewayProxyResponse, Error> {
    let body = proxy_request.body.unwrap();
    let request_body = request_body_from_string(&body);
    let mut user = request_body.user;
    let connection_id = proxy_request.request_context.connection_id.unwrap();

    info!("RequestId: {} updating user with id: {}", c.request_id, user.id);
    user.modified_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
    let add_user_result = upsert_user(&user).await;
    if add_user_result.as_ref().is_err() {
        error!("RequestId: {} Failed to upsert user for user with id {}", c.request_id, user.id);
        error!("RequestId: {} Error: {}", c.request_id, add_user_result.as_ref().err().unwrap());
        return Err(Error::from("Generic, unknown error"));
    }
    let response_body = ResponseBody {
        request_id: request_body.request_id.to_string(),
        message_type: "ACKNOWLEDGEMENT".to_string(),
        status: "SUCCESS".to_string(),
    };

    let response_body_string = response_body_from_struct(&response_body);
    let post_message_result = post_message_to_websocket(&connection_id, &response_body_string, &c.request_id).await;
    if post_message_result.is_err() {
        return Err(Error::from("Generic, unknown error"));
    }
    let mut headers: HashMap<String, String> = HashMap::new();
    headers.insert("Access-Control-Allow-Origin".to_string(), "*".to_string());
    let response = ApiGatewayProxyResponse {
        status_code: 200,
        headers,
        multi_value_headers: Default::default(),
        body: Some(response_body_string),
        is_base64_encoded: None,
    };
    Ok(response)
}

fn request_body_from_string(body: &String) -> RequestBody {
    let request_body: RequestBody = serde_json::from_str(&*body).unwrap();
    request_body
}

fn response_body_from_struct(response_body: &ResponseBody) -> String {
    let response_body = serde_json::to_string(&response_body);
    response_body.unwrap()
}

async fn post_message_to_websocket(connection_id: &String, message_body: &String, request_id: &String) -> Result<(), Error> {
    info!("RequestId: {} Using domain: {} and stage: {} for the websocket connection: {}", &request_id, &WEBSOCKET.to_string(), &STAGE.to_string(), &connection_id);
    info!("RequestId: {} With following response: {}", &request_id, &message_body);
    let send_websocket_result = send_message_to_websocket(&WEBSOCKET.to_string(),
                                                          &STAGE.to_string(),
                                                          &connection_id,
                                                          &message_body).await;
    if send_websocket_result.as_ref().is_err() {
        error!("RequestId: {} Failed to send message to websocket with connection id: {}", &request_id, &connection_id);
        error!("RequestId: {} Error: {}", &request_id, send_websocket_result.as_ref().err().as_ref().unwrap().to_string());
        return Err(Error::from("Failed to post message to websocket"));
    };
    Ok(())
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebSocketRequest {
    #[serde(rename = "domainName")]
    pub domain_name: String,
    pub stage: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RequestBody {
    #[serde(rename = "requestId")]
    pub request_id: String,
    pub action: String,
    pub user: User,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ResponseBody {
    #[serde(rename = "requestId")]
    pub request_id: String,
    #[serde(rename = "messageType")]
    pub message_type: String,
    pub status: String,
}