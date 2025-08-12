use std::collections::HashMap;

use chat_conversation_dao::{get_paginated_unsubscribed_chat_conversations_by_store_id_from_db};
use chat_websocket_connection_dao::send_message_to_websocket;
use common_lambda::{ApiGatewayProxyResponse, APIGatewayV2ProxyRequestEvent, ResultsPage};
use lambda_runtime::{Context, Error};
use log::{self, error, info};
use serde::{Deserialize, Serialize};
use chat_conversation_dto::{ChatConversationMessage};

const WEBSOCKET: &'static str = "p77p1t3fnk.execute-api.ap-southeast-1.amazonaws.com";
const STAGE: &'static str = "prod";

#[cfg(test)]
mod tests {
    use common_lambda::{ApiGatewayRequestIdentity, APIGatewayV2ProxyRequestContext, APIGatewayV2ProxyRequestEvent};
    use chrono::{Utc, TimeZone};
    use lambda_runtime::Context;

    use crate::{my_handler, ResponseBody};

    #[tokio::test]
    async fn send_command_to_websocket_test() {
        let store_id = "14b728b7-af0c-4e8a-b46f-d81b6edebda6".to_string();
        let identity = ApiGatewayRequestIdentity {
            cognito_identity_pool_id: None,
            account_id: None,
            cognito_identity_id: None,
            caller: None,
            api_key: None,
            api_key_id: None,
            access_key: None,
            source_ip: None,
            cognito_authentication_type: None,
            cognito_authentication_provider: None,
            user_arn: None,
            user_agent: None,
            user: None,
        };

        let request_body = format!(r#"{{
                "requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5",
                "action": "fetchUnsubscribedConversationsByStoreId",
                "storeId": "{}",
                "limit": 25
           }}"#, store_id);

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
                connection_id: Some("HYun5cZXSQ0CEFA=".to_string()),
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

        let send_message_result = my_handler(proxy_request, Context::default()).await;
        assert_eq!(send_message_result.as_ref().is_ok(), true);

        let result = send_message_result.as_ref().unwrap();
        if let Some(response_body) = &result.body {
            let body = response_body_from_string(&response_body);
            assert_eq!(body.conversations.is_empty(), false);
            assert_eq!(body.results_page.scanned_count.unwrap() > 0, true);
            assert_eq!(body.results_page.count.unwrap() > 0, true);

            let date_format = "%Y-%m-%dT%H:%M:%S%.3fZ";

            let mut previous_created_at = Utc.datetime_from_str(&body.conversations[0].conversation_created_at, date_format).unwrap();
            for conversation in &body.conversations {
                assert_ne!(conversation.status, "SUBSCRIBED".to_string());
                let current_created_at = Utc.datetime_from_str(&conversation.conversation_created_at, date_format).unwrap();
                assert_eq!(current_created_at <= previous_created_at, true);
                previous_created_at = current_created_at;

                if conversation.last_message.is_some() {
                    let last_message = conversation.last_message.as_ref().unwrap();
                    dbg!(last_message);
                    assert_eq!(last_message.conversation_id, conversation.conversation_id);
                }
            }
        }

    }

    fn response_body_from_string(body: &String) -> ResponseBody {
        let request_body: ResponseBody = serde_json::from_str(&*body).unwrap();
        request_body
    }
}

pub async fn my_handler(proxy_request: APIGatewayV2ProxyRequestEvent, c: Context) -> Result<ApiGatewayProxyResponse, Error> {
    let body = proxy_request.body.unwrap();
    let request_body = request_body_from_string(&body);
    let store_id = request_body.store_id;
    let start_key = request_body.start_key;
    let limit = request_body.limit;
    let connection_id = proxy_request.request_context.connection_id.unwrap();

    info!("RequestId: {} fetch unsubscribed conversations by store_id : {}", c.request_id, &store_id);

    let conversations_result = get_paginated_unsubscribed_chat_conversations_by_store_id_from_db(&store_id, start_key, limit).await;

    if conversations_result.as_ref().is_err() {
        error!("RequestId: {} failed to fetch unsubscribed conversations with store_id {}", c.request_id, &store_id);
        error!("RequestId: {} error: {}", c.request_id, conversations_result.as_ref().err().as_ref().unwrap().to_string());
        return Err(Error::from("Generic, unknown error"));
    }

    let conversations_pair = conversations_result.unwrap();
    let conversations = conversations_pair.0.into_iter()
        .filter(|c| c.last_message.is_some())
        .collect();
    let results_page = conversations_pair.1;

    let websocket_request = WebSocketRequest {
        domain_name: WEBSOCKET.to_string(),
        stage: STAGE.to_string(),
    };

    let response_body = ResponseBody {
        request_id: request_body.request_id.to_string(),
        conversations,
        results_page,
        message_type: "Acknowledgement".to_string(),
        status: "FETCHED".to_string(),
    };
    let response_body_string = response_body_from_struct(&response_body);

    info!("RequestId: {} using domain: {} and stage: {} for the websocket connection", c.request_id, &websocket_request.domain_name, &websocket_request.stage);
    info!("RequestId: {} with following response: {}", c.request_id, &response_body_string);
    let send_websocket_result = send_message_to_websocket(&websocket_request.domain_name,
                                                          &websocket_request.stage,
                                                          &connection_id,
                                                          &response_body_string).await;
    if send_websocket_result.as_ref().is_err() {
        error!("RequestId: {} failed to send message to websocket with connection id: {}", c.request_id, &connection_id);
        error!("RequestId: {} error: {}", c.request_id, send_websocket_result.as_ref().err().as_ref().unwrap().to_string());
        return Err(Error::from("Generic, unknown error"));
    };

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
    #[serde(rename = "storeId")]
    pub store_id: String,
    pub limit: i64,
    #[serde(rename = "startKey")]
    pub start_key: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ResponseBody {
    #[serde(rename = "requestId")]
    pub request_id: String,
    #[serde(rename = "conversations")]
    pub conversations: Vec<ChatConversationMessage>,
    #[serde(rename = "resultsPage")]
    pub results_page: ResultsPage,
    #[serde(rename = "messageType")]
    pub message_type: String,
    pub status: String,
}