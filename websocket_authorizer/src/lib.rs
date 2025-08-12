extern crate hex;

use lambda_runtime::{Context, Error};
use log::{self, info};
use common_lambda::{APIGatewayV2ProxyRequestEvent};
use serde::{Serialize, Deserialize};
use chrono::{Utc, DateTime, NaiveDateTime};
use sha2::Sha256;
use hmac::{Hmac, Mac, NewMac};
use rusoto_ssm::{GetParameterRequest, SsmClient, Ssm};

const REGION: &'static str = "ap-southeast-1";
const ACCOUNT: &'static str = "536695592219";

#[cfg(test)]
mod tests {
    use crate::{my_handler, calculate_signature, is_valid};
    use lambda_runtime::Context;
    use common_lambda::{APIGatewayV2ProxyRequestEvent, APIGatewayV2ProxyRequestContext, ApiGatewayRequestIdentity};
    use std::collections::HashMap;
    use chrono::Utc;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn valid_signature_test() {
        let timestamp = "1610215516881".to_string();
        let device_id = "123456789";
        let key = "123456";

        let valid_signature = "f805fa6b433924bc761167341d1ac4ffaa04fcb76d9fe27212915a6e9f08651a";
        let calculated_signature = calculate_signature(&key.to_string(), &device_id.to_string(), &timestamp.to_string());

        println!("wscat -c wss://6kdn2d1h5h.execute-api.ap-southeast-1.amazonaws.com/prod -H \"signature:{}\" -H \"timestamp:{}\" -H \"deviceId:{}\"",
                 &calculated_signature,
                 &timestamp,
                 &device_id
        );

        assert_eq!(&calculated_signature, &valid_signature);
    }

    #[test]
    fn invalid_signature_test() {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis().to_string();
        let device_id = "77d4bbe4ce7dac52";
        let key = "6460662e217c7a9f899208dd70a2c28abdea42f128666a9b78e6c0c064846493";

        let valid_signature = "6460662e217c7a9f899208dd70a2c28abdea42f128666a9b78e6c0c064846493";
        let calculated_signature = calculate_signature(&key.to_string(), &device_id.to_string(), &timestamp.to_string());

        println!("wscat -c wss://6kdn2d1h5h.execute-api.ap-southeast-1.amazonaws.com/prod -H \"signature:{}\" -H \"timestamp:{}\" -H \"deviceId:{}\"",
                 &calculated_signature,
                 &timestamp,
                 &device_id
        );

        assert_ne!(&calculated_signature, &valid_signature);
    }

    #[test]
    fn expired_timestamp_test() {
        let timestamp = "1610215516881";
        let is_valid = is_valid(&timestamp.to_string());

        assert_eq!(&is_valid, &false);
    }

    #[test]
    fn valid_timestamp_test() {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis().to_string();
        let is_valid = is_valid(&timestamp);

        assert_eq!(&is_valid, &true);
    }

    #[tokio::test]
    async fn allow_websocket_connection() {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis().to_string();
        let device_id = "123456789";
        let key = "123456";

        let signature = calculate_signature(&key.to_string(), &device_id.to_string(), &timestamp.to_string());
        
        let headers = HashMap::from([
            ("timestamp".to_string(), timestamp.to_string()),
            ("signature".to_string(), signature.to_string()),
            ("deviceId".to_string(), device_id.to_string()),  
        ]);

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
        
        let proxy_request = APIGatewayV2ProxyRequestEvent {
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
                stage: None,
                request_id: None,
                identity,
                resource_path: None,
                authorizer: Default::default(),
                http_method: None,
                apiid: Some("12345667".to_string()),
                connected_at: 0,
                connection_id: Some("abcdefg".to_string()),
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
            body: None,
            is_base64_encoded: None,
        };

        let authorization_result = my_handler(proxy_request, Context::default()).await;

        assert_eq!(authorization_result.is_ok(), true);
        assert_eq!(authorization_result.unwrap().policy_document.statement.first().unwrap().effect, "Allow")
    }

    #[tokio::test]
    async fn deny_websocket_connection() {
        let timestamp = "1612024995881";
        let device_id = "123456789";
        let key = "1234560";

        let signature = calculate_signature(&key.to_string(), &device_id.to_string(), &timestamp.to_string());
        
        let headers = HashMap::from([
            ("timestamp".to_string(), timestamp.to_string()),
            ("signature".to_string(), signature.to_string()),
            ("deviceId".to_string(), device_id.to_string()),  
        ]);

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
        
        let proxy_request = APIGatewayV2ProxyRequestEvent {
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
                stage: None,
                request_id: None,
                identity,
                resource_path: None,
                authorizer: Default::default(),
                http_method: None,
                apiid: Some("12345667".to_string()),
                connected_at: 0,
                connection_id: Some("abcdefg".to_string()),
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
            body: None,
            is_base64_encoded: None,
        };

        let authorization_result = my_handler(proxy_request, Context::default()).await;

        println!("{:?}", authorization_result);

        assert_eq!(authorization_result.is_ok(), true);
        assert_eq!(authorization_result.unwrap().policy_document.statement.first().unwrap().effect, "Deny")
    }
}


pub async fn my_handler(proxy_request: APIGatewayV2ProxyRequestEvent, c: Context) -> Result<IAMPolicyDocument, Error> {
    let connection_id = proxy_request.request_context.connection_id;
    info!("RequestId: {} establishing connection with id: {}", c.request_id, &connection_id.as_ref().unwrap());

    let headers = proxy_request.headers;
    let api_id = proxy_request.request_context.apiid.unwrap();
    let timestamp = headers.get("timestamp").unwrap();
    let signature = headers.get("signature").unwrap();
    let device_id = headers.get("deviceId").unwrap();

    info!("Using following device: {}", device_id);

    let pin_code = get_pin_code_from_ssm(device_id);
    let resource = format!("arn:aws:execute-api:{}:{}:{}/*/$connect", REGION, ACCOUNT, &api_id);
    info!("Using following resource: {}", resource);

    let calculated_signature = calculate_signature(&pin_code.to_string(), &device_id, &timestamp);
    info!("Value for calculated signature: {}", calculated_signature);
    info!("Value for provided signature: {}", signature);

    let mut auth = "Deny";

    if signature == &calculated_signature && is_valid(&timestamp) {
        auth = "Allow"
    }

    info!("Auth value: {}", auth);

    let iam_policy = IAMPolicyDocument {
        principal_id: "user".to_string(),
        policy_document: Document {
            version: "2012-10-17".to_string(),
            statement: vec![Statement {
                action: "execute-api:Invoke".to_string(),
                effect: auth.to_string(),
                resource,
            }],
        },
    };

    Ok(iam_policy)
}

fn get_pin_code_from_ssm(device_id: &String) -> String {
    let mut pin_code = "000000".to_string();
    let ssm_client = SsmClient::new(REGION.parse().unwrap());
    let parameter = format!("device_{}_pincode", device_id);
    let parameter_result = ssm_client.get_parameter(GetParameterRequest { name: parameter, with_decryption: None }).sync();

    if parameter_result.as_ref().is_err() {
        info!("Parameter for this device could not be retrieved: {}", device_id);
    } else {
        pin_code = parameter_result.as_ref().unwrap().parameter.as_ref().unwrap().value.as_ref().unwrap().to_string();
    }
    pin_code
}

fn is_valid(timestamp: &String) -> bool {
    let instant = timestamp.parse::<i64>().unwrap() / 1000;
    let datetime = DateTime::<Utc>::from_utc(NaiveDateTime::from_timestamp(instant, 0), Utc);

    info!("Datetime: {}", datetime.date());

    let duration = Utc::now().signed_duration_since(datetime);
    info!("Elapsed duration in minutes: {}", duration.num_minutes());
    duration.num_minutes() < 5
}

pub fn calculate_signature(key: &String, device_id: &String, timestamp: &String) -> String {
    type HmacSha256 = Hmac<Sha256>;
    let mut mac = HmacSha256::new_varkey(key.as_ref())
        .expect("HMAC can take key of any size");
    mac.update(format!("{}{}", device_id, timestamp).as_ref());
    let result = mac.finalize();
    let hmac = result.into_bytes();
    hex::encode(hmac)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Statement {
    #[serde(rename = "Action")]
    pub action: String,
    #[serde(rename = "Effect")]
    pub effect: String,
    #[serde(rename = "Resource")]
    pub resource: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Document {
    #[serde(rename = "Version")]
    pub version: String,
    #[serde(rename = "Statement")]
    pub statement: Vec<Statement>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IAMPolicyDocument {
    #[serde(rename = "principalId")]
    pub principal_id: String,
    #[serde(rename = "policyDocument")]
    pub policy_document: Document,
}