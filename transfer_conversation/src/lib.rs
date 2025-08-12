use chat_conversation_dao::{chat_conversation_by_id_from_db, upsert_chat_conversation, upsert_chat_conversation_subscriptions, chat_user_availability_by_user_and_store_id_from_db, delete_chat_conversation_subscriptions_by_user_id_and_conversation_id};
use chat_conversation_dto::ChatConversationSubscription;
use chat_websocket_connection_dao::send_message_to_websocket;
use chrono::{SecondsFormat, Utc};
use common_lambda::{ApiGatewayProxyResponse, APIGatewayV2ProxyRequestEvent, successful_response_from_body};
use lambda_runtime::{Context, Error};
use log::{self, error, info};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const WEBSOCKET: &'static str = "p77p1t3fnk.execute-api.ap-southeast-1.amazonaws.com";
const STAGE: &'static str = "prod";

#[cfg(test)]
mod tests {
    use lambda_runtime::Context;

    use chat_conversation_dao::{upsert_chat_conversation_subscriptions, chat_conversation_subscriptions_by_user_id_and_conversation_id_from_db};
    use chat_conversation_dto::ChatConversationSubscription;
    use common_lambda::{ApiGatewayRequestIdentity, APIGatewayV2ProxyRequestContext, APIGatewayV2ProxyRequestEvent};

    use crate::my_handler;

    #[tokio::test]
    async fn send_command_to_websocket_test() {
        let from_user_id = "ap-southeast-1:8b2b41f9-c2b7-45e5-8e8d-a323d6877e3d".to_string();
        let to_user_id = "ap-southeast-1:5a8e7df5-62ac-4de6-a83a-8677f607c85f".to_string();
        let subscription_id = "TestID7620210819163900".to_string();
        let conversation_id = "cb700d3f-7c19-47a3-ace9-b130de12d830".to_string();

        let chat_conversation_subscription = ChatConversationSubscription {
            id: subscription_id.to_owned(),
            status: "NEW".to_string(),
            created_by: from_user_id.to_owned(),
            created_at: "today".to_string(),
            modified_by: from_user_id.to_owned(),
            modified_at: "today".to_string(),
            user_id: from_user_id.to_owned(),
            conversation_id: conversation_id.to_owned(),
        };
        let add_chat_conversation_subscription_result = upsert_chat_conversation_subscriptions(&chat_conversation_subscription).await;
        assert_eq!(&add_chat_conversation_subscription_result.as_ref().is_ok(), &true);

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
                "action": "transferConversation",
                "fromUserId": "{}",
                "toUserId": "{}",
                "conversationId": "{}"
           }}"#, from_user_id.to_owned(), to_user_id.to_owned(), conversation_id.to_owned());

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
                connection_id: Some("EaC3XcjQSQ0CHyA=".to_string()),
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
        assert!(send_message_result.as_ref().is_ok());

        let subscriptions_result = chat_conversation_subscriptions_by_user_id_and_conversation_id_from_db(&to_user_id, &conversation_id).await;
        assert!(subscriptions_result.as_ref().is_ok());

        let subscriptions = subscriptions_result.as_ref().unwrap();
        for subscription in subscriptions {
            assert_eq!(subscription.user_id, to_user_id);
            assert_eq!(subscription.created_by, from_user_id);
        }
    }
}

pub async fn my_handler(proxy_request: APIGatewayV2ProxyRequestEvent, c: Context) -> Result<ApiGatewayProxyResponse, Error> {
    let body = proxy_request.body.unwrap();
    let request_body = request_body_from_string(&body);
    let from_user_id = request_body.from_user_id;
    let to_user_id = request_body.to_user_id;
    let conversation_id = request_body.conversation_id;
    let connection_id = proxy_request.request_context.connection_id.unwrap();

    info!("RequestId: {} transfer conversation from user {} to user {}", c.request_id, &from_user_id, &to_user_id);

    let conversation_result = chat_conversation_by_id_from_db(&conversation_id).await;

    if conversation_result.as_ref().is_err() {
        error!("RequestId: {} Failed to fetch conversation with id {}", c.request_id, conversation_id);
        error!("RequestId: {} Error: {}", c.request_id, conversation_result.as_ref().err().as_ref().unwrap().to_string());
        return Err(Error::from("Element not found"));
    }
    let conversations = conversation_result.as_ref().unwrap();
    if conversations.is_empty() {
        error!("RequestId: {} No conversation found with id {}", c.request_id, &conversation_id);
        return Err(Error::from("Element not found"));
    }

    let timestamp = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
    let mut conversation = conversations.first().unwrap().to_owned();
    conversation.status = "SUBSCRIBED".to_string();
    conversation.modified_by = from_user_id.to_owned();
    conversation.modified_at = timestamp.to_owned();

    let update_conversation_result = upsert_chat_conversation(&conversation).await;
    if update_conversation_result.as_ref().is_err() {
        error!("RequestId: {} Failed to update conversation with id {}", c.request_id, conversation_id);
        error!("RequestId: {} Error: {}", c.request_id, update_conversation_result.as_ref().err().as_ref().unwrap().to_string());
        return Err(Error::from("Generic, unknown error"));
    }

    let subscription_id = Uuid::new_v4().to_string();
    let chat_conversation_subscription = ChatConversationSubscription {
        id: subscription_id.to_owned(),
        status: "NEW".to_string(),
        conversation_id: conversation_id.to_owned(),
        user_id: to_user_id.to_owned(),
        created_by: from_user_id.to_owned(),
        created_at: timestamp.to_owned(),
        modified_by: "".to_string(),
        modified_at: "".to_string(),
    };
    let add_chat_conversation_subscription_result = upsert_chat_conversation_subscriptions(&chat_conversation_subscription).await;
    if add_chat_conversation_subscription_result.as_ref().is_err() {
        error!("RequestId: {} Failed to add subscription for conversation with id {}", c.request_id, conversation_id);
        error!("RequestId: {} Error: {}", c.request_id, add_chat_conversation_subscription_result.as_ref().err().as_ref().unwrap().to_string());
        return Err(Error::from("Generic, unknown error"));
    }
    info!("RequestId: {} successfully updated conversation subscription with id: {}", c.request_id, &conversation.id, );

    let delete_result = delete_chat_conversation_subscriptions_by_user_id_and_conversation_id(&from_user_id, &conversation_id).await;
    if delete_result.as_ref().is_err() {
        error!("Request id: {}. Failed to fetch conversation subscription with user id {} and conversation id {}", c.request_id, &from_user_id, &conversation_id);
        error!("Request id: {}. Error: {}", c.request_id, update_conversation_result.as_ref().err().as_ref().unwrap().to_string());
        return Err(Error::from("Element not found"));
    }

    let websocket_request = WebSocketRequest {
        domain_name: WEBSOCKET.to_string(),
        stage: STAGE.to_string(),
    };

    // Replace this with send subscription transfer notification to the new agent
    send_subscription_notification_to_user(&chat_conversation_subscription, &to_user_id, &conversation.store_id, &websocket_request).await;

    let response_body = ResponseBody {
        request_id: request_body.request_id.to_string(),
        conversation_id: conversation_id.to_owned(),
        subscription_id: subscription_id.to_owned(),
        message_type: "Acknowledgement".to_string(),
        status: "SUBSCRIBED".to_string(),
    };
    let response_body_string = response_body_from_struct(&response_body);

    info!("RequestId: {} Using domain: {} and stage: {} for the websocket connection", c.request_id, &websocket_request.domain_name, &websocket_request.stage);
    info!("RequestId: {} With following response: {}", c.request_id, &response_body_string);
    let send_websocket_result = send_message_to_websocket(&websocket_request.domain_name,
                                                          &websocket_request.stage,
                                                          &connection_id,
                                                          &response_body_string).await;
    if send_websocket_result.as_ref().is_err() {
        error!("RequestId: {} Failed to send message to websocket with connection id: {}", c.request_id, &connection_id);
        error!("RequestId: {} Error: {}", c.request_id, send_websocket_result.as_ref().err().as_ref().unwrap().to_string());
        return Err(Error::from("Generic, unknown error"));
    };

    let response = successful_response_from_body(&response_body_string);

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

fn message_response_body_from_struct(response_body: &MessageResponseBody) -> String {
    let response_body = serde_json::to_string(&response_body);
    response_body.unwrap()
}

async fn send_subscription_notification_to_user(subscription: &ChatConversationSubscription, user_id: &String, store_id: &String, websocket_request: &WebSocketRequest) {
    let chat_user_availability_result = chat_user_availability_by_user_and_store_id_from_db(&user_id, &store_id).await;
    if chat_user_availability_result.as_ref().is_ok() {
        for chat_user_availability in chat_user_availability_result.as_ref().unwrap() {
            send_message_to_user(&chat_user_availability.connection_id, &subscription.conversation_id, &subscription.id, &subscription.user_id, websocket_request).await
        }
    }
}

async fn send_message_to_user(connection_id: &String, conversation_id: &String, subscription_id: &String, subscriber_id: &String, websocket_request: &WebSocketRequest) {
    let response_body = MessageResponseBody {
        request_id: Uuid::new_v4().to_string(),
        conversation_id: conversation_id.to_owned(),
        subscription_id: subscription_id.to_owned(),
        subscriber_id: subscriber_id.to_owned(),
        message_type: "SUBSCRIPTION_EVENT".to_string(),
        status: "SUBSCRIBED".to_string(),
    };
    let response_body_string = message_response_body_from_struct(&response_body);

    info!("Using domain: {} and stage: {} for the websocket connection", &websocket_request.domain_name, &websocket_request.stage);
    info!("With following response: {}", &response_body_string);
    let send_websocket_result = send_message_to_websocket(&websocket_request.domain_name,
                                                          &websocket_request.stage,
                                                          &connection_id,
                                                          &response_body_string).await;
    if send_websocket_result.as_ref().is_err() {
        error!("Failed to send message to websocket with connection id: {}", &connection_id);
        error!("Error: {}", send_websocket_result.as_ref().err().as_ref().unwrap().to_string());
    };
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
    #[serde(rename = "fromUserId")]
    pub from_user_id: String,
    #[serde(rename = "toUserId")]
    pub to_user_id: String,
    #[serde(rename = "conversationId")]
    pub conversation_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ResponseBody {
    #[serde(rename = "requestId")]
    pub request_id: String,
    #[serde(rename = "conversationId")]
    pub conversation_id: String,
    #[serde(rename = "subscriptionId")]
    pub subscription_id: String,
    #[serde(rename = "messageType")]
    pub message_type: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MessageResponseBody {
    #[serde(rename = "requestId")]
    pub request_id: String,
    #[serde(rename = "conversationId")]
    pub conversation_id: String,
    #[serde(rename = "subscriptionId")]
    pub subscription_id: String,
    #[serde(rename = "subscriberId")]
    pub subscriber_id: String,
    #[serde(rename = "messageType")]
    pub message_type: String,
    pub status: String,
}