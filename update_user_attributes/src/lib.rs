use std::collections::HashMap;
use std::env;

use lambda_runtime::{Context, Error};
use log::{self, error, info};
use rusoto_cognito_idp::{AdminUpdateUserAttributesRequest, AttributeType, CognitoIdentityProvider, CognitoIdentityProviderClient};
use serde::{Deserialize, Serialize};

const USER_POOL_ID: &'static str = "ap-southeast-1_shbaqwQz2";

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use lambda_runtime::Context;

    use crate::{my_handler, UpdateAttributesRequestBody};

    #[tokio::test]
    async fn update_user_attributes_test() {
        let mut attributes = HashMap::new();
        attributes.insert("email".to_string(), "flavio@inspify.com".to_string());
        attributes .insert("email_verified".to_string(),"true".to_string());
        let update_request = UpdateAttributesRequestBody { username: "flavio_chopard_hj".to_string(), attributes };
        let admin_update_result = my_handler(update_request, Context::default()).await;
        let response = admin_update_result.as_ref().unwrap().to_owned();
        assert_eq!(&response, &"OK".to_string());
    }
}

pub async fn my_handler(update_request: UpdateAttributesRequestBody, c: Context) -> Result<String, Error> {
    let username = update_request.username;
    let attributes = update_request.attributes;
    info!("RequestId: {} update user attributes for username: {}", c.request_id, username);

    let cognito_identity_provider_client = instantiate_cognito_idp();

    let user_attributes = attributes.into_iter().map(|entry| AttributeType { name: entry.0, value: Some(entry.1) }).collect();

    let admin_update_user_attributes_request = AdminUpdateUserAttributesRequest {
        client_metadata: None,
        user_attributes,
        user_pool_id: USER_POOL_ID.to_string(),
        username: username.to_owned(),
    };
    let admin_update_user_attributes_result = cognito_identity_provider_client.admin_update_user_attributes(admin_update_user_attributes_request).await;
    if admin_update_user_attributes_result.is_err() {
        error!("RequestId: {} Failed to update user attributes {}", c.request_id, &username);
        error!("RequestId: {} Error {}", c.request_id, admin_update_user_attributes_result.as_ref().err().unwrap());
        return Err(Error::from("Generic, unknown error"));
    }

    info!("RequestId: {} successfully updated user attributes for user: {}", c.request_id, username);
    Ok("OK".to_string())
}

fn instantiate_cognito_idp() -> CognitoIdentityProviderClient {
    let mut region: String = "ap-southeast-1".to_string();
    let region_result = env::var("AWS_REGION");
    if region_result.is_ok() {
        region = region_result.unwrap();
    }
    CognitoIdentityProviderClient::new(region.to_string().to_owned().parse().unwrap())
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateAttributesRequestBody {
    pub username: String,
    pub attributes: HashMap<String, String>,
}