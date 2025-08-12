use application_inventory_dao::{delete_application_inventory_item_by_device_id};
use cognito_dao::{delete_user_with_pool_id};
use lambda_runtime::{Error, LambdaEvent};
use log::{error, info, warn};
use rusoto_ssm::{SsmClient, Ssm, DeleteParametersRequest, DeleteParametersError, DeleteParametersResult, GetParametersRequest};
use rusoto_core::{Region, RusotoError};
use serde::{Deserialize, Serialize};
use store_device_dao::{delete_store_device_by_id_and_store_id, get_store_device_by_device_id};
use user_dao::{delete_user_by_id, ssp_users_by_username_from_db, lense_users_by_username_from_db, lensescreen_users_by_username_from_db};
use user_dto::{User, Entitlement};
use lense_bar_configuration_dao::delete_lense_bar_configuration;

#[cfg(test)]
mod tests {
    use application_inventory_dao::upsert_application_inventory_item;
    use application_inventory_dto::ApplicationInventoryItem;
    use crate::{UnregisterDeviceRequest, my_handler, delete_ssm_entries, delete_user_entries, get_cognito_data_ssm};
    use cognito_dao::{create_user_with_pool_id, get_user_with_pool_id};
    use lambda_runtime::{Context, LambdaEvent, Service, service_fn};
    use rusoto_ssm::{SsmClient, Ssm, GetParameterRequest, PutParameterRequest};
    use rusoto_core::Region;
    use std::collections::HashMap;
    use store_device_dao::upsert_store_device;
    use store_device_dto::StoreDevice;
    use user_dao::{upsert_user, user_by_id_from_db, ssp_users_by_username_from_db};
    use user_dto::{User, Entitlement};

    #[tokio::test]
    async fn delete_ssm_entry_test() {
        let device_id = "6e88ad36-6065-473c-8ed5-e70101b273e9".to_string();
        create_ssm_entries_helper(&device_id).await;

        let names = get_ssm_entries(&device_id).await;
        assert_eq!(names.len(), 2);
        assert_eq!(names[0], format!("device_{}_pincode", device_id));
        assert_eq!(names[1], format!("device_{}_credentials", device_id));

        let delete_result = delete_ssm_entries(&device_id).await;
        assert!(delete_result.as_ref().is_ok());

        let names = get_ssm_entries(&device_id).await;
        assert!(names.is_empty());
    }

    #[tokio::test]
    async fn delete_user_entries_test() {
        let user_id = "ffb33567-2f0f-48b2-8728-f7c63b22d05c".to_string();
        let username = "test_user".to_string();
        let cognito_pools = get_cognito_data_ssm(&"SSPUserPoolData".to_string()).await;

        create_user_entries_helper(&user_id, &username).await;

        let delete_result = delete_user_entries(&username, &cognito_pools).await;
        assert_eq!(delete_result.as_ref().is_ok(), true);

        for cognito_pool in cognito_pools {
            let get_result = get_user_with_pool_id(&username, &cognito_pool.pool_id).await;
            assert_eq!(get_result.as_ref().is_err(), true);
        }

        let ssp_result = ssp_users_by_username_from_db(&username).await;
        assert_eq!(ssp_result.as_ref().is_ok(), true);
        assert_eq!(ssp_result.as_ref().unwrap().is_empty(), true);

        let id_result = user_by_id_from_db(&user_id).await;
        assert_eq!(id_result.as_ref().is_ok(), true);
        assert_eq!(id_result.as_ref().unwrap().is_empty(), true);
    }

    #[tokio::test]
    async fn unregister_android_device_test() {
        let device_id = "742f821f-564d-4d98-90bb-895732e62887".to_string();
        let store_id = "d63abcef-2d28-4fd0-bd07-4204281c9cd3".to_string();
        let user_id = "ffb33567-2f0f-48b2-8728-f7c63b22d05c".to_string();
        let username = format!("ssp_{}", device_id);

        create_user_entries_helper(&user_id, &username).await;
        create_application_inventory_helper(&device_id, &store_id).await;
        create_store_device_helper(&device_id, &store_id).await;
        create_ssm_entries_helper(&device_id).await;

        let request = UnregisterDeviceRequest {
            device_id: device_id.to_string(),
            store_id: store_id.to_string(),
        };

        let mut service = service_fn(my_handler);
        let unregister_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;

        assert!(unregister_result.as_ref().is_ok());
    }

    #[tokio::test]
    async fn unregister_non_existent_android_device_test() {
        let device_id = "non-existent-device-id".to_string();
        let store_id = "d63abcef-2d28-4fd0-bd07-4204281c9cd3".to_string();

        let request = UnregisterDeviceRequest {
            device_id: device_id.to_string(),
            store_id: store_id.to_string(),
        };

        let mut service = service_fn(my_handler);
        let unregister_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;

        assert!(unregister_result.as_ref().is_err());
        assert_eq!(unregister_result.as_ref().unwrap_err().to_string(), "Element not found".to_string());
    }

    #[tokio::test]
    async fn get_cognito_data_ssm_test() {
        let name = "SSPUserPoolData".to_string();
        get_cognito_data_ssm(&name).await;
    }

    async fn create_ssm_entries_helper(device_id: &String) {
        let ssm_client = SsmClient::new(Region::ApSoutheast1);

        let params = vec![format!("device_{}_pincode", device_id), format!("device_{}_credentials", device_id)];
        for param in params {
            let result = ssm_client.put_parameter(PutParameterRequest {
                name: param.to_string(),
                value: format!("{}_value", param.to_string()),
                type_: Some("String".to_string()),
                overwrite: Some(true),
                ..Default::default()
            }).await;
            assert_eq!(result.as_ref().is_ok(), true);
        }
    }

    async fn get_ssm_entries(device_id: &String) -> Vec<String> {
        let ssm_client = SsmClient::new(Region::ApSoutheast1);
        let params = vec![format!("device_{}_pincode", device_id), format!("device_{}_credentials", device_id)];
        let mut items: Vec<String> = vec![];

        for param in params {
            let result = ssm_client.get_parameter(GetParameterRequest {
                name: param,
                ..Default::default()
            }).await;

            if let Ok(res) = result {
                if let Some(param) = res.parameter {
                    if let Some(name) = param.name {
                        items.push(name);
                    }
                }
            }
        }

        items
    }

    async fn create_user_entries_helper(user_id: &String, username: &String) {
        let attributes = HashMap::new();
        let mut entitlements = Vec::new();
        entitlements.push(
            Entitlement { entitlement_type: "TEST".to_string(), uuid: "12345".to_string() }
        );
        let cognito_pools = get_cognito_data_ssm(&"SSPUserPoolData".to_string()).await;

        for cognito_pool in cognito_pools {
            let create_result = create_user_with_pool_id(&username, &attributes, &cognito_pool.pool_id).await;
            assert_eq!(create_result.as_ref().is_ok(), true);
        }

        let user = User {
            id: user_id.to_owned(),
            alias: "test user".to_string(),
            email: "testuser@test.test".to_string(),
            enabled: 0,
            first_name: "test".to_string(),
            last_name: "user".to_string(),
            full_name: "test user".to_string(),
            user_name: username.to_string(),
            mobile_phone_country_code: "00".to_string(),
            mobile_number: "0000000".to_string(),
            user_type: "ssp".to_string(),
            created_at: "1593521940".to_string(),
            modified_at: "".to_string(),
            sub: "NA".to_string(),
            entitlements,
            ..Default::default()
        };
        let upsert_result = upsert_user(&user).await;
        assert_eq!(upsert_result.as_ref().is_ok(), true);
    }

    async fn create_application_inventory_helper(device_id: &String, store_id: &String) {
        let application_inventory = ApplicationInventoryItem {
            id: "2b35122e-ef4a-4a46-af2d-242feaa07bf7".to_string(),
            application_name: "test application inventory item config 1".to_string(),
            lensebar_configuration_id: "83ac9585-83a0-45b7-a96f-d25257025320".to_string(),
            brand: "2987429834".to_string(),
            store_id: store_id.to_string(),
            version: "1.2.3".to_string(),
            device_id: device_id.to_string(),
            artifact_url: "artifact-url".to_string(),
            created_at: "today".to_string(),
            created_by: "flavio".to_string(),
            modified_at: "".to_string(),
            modified_by: "".to_string(),
            connection_id: "".to_string(),
            pin_code: "".to_string(),
        };

        let inventory_result = upsert_application_inventory_item(&application_inventory).await;
        assert_eq!(inventory_result.as_ref().is_ok(), true);
    }

    async fn create_store_device_helper(device_id: &String, store_id: &String) {
        let store_device = StoreDevice {
            brand: "396fa84a-1573-4aac-be36-1fd1f3413c62".to_string(),
            store_id: store_id.to_owned(),
            device_id: device_id.to_owned(),
            device_type: "SSP".to_string(),
            created_at: "today".to_string(),
            created_by: "flavio".to_string(),
            modified_at: "".to_string(),
            modified_by: "".to_string(),
            name: "Streaming Studio Pro 1".to_string(),
            status: "AVAILABLE".to_string(),
        };
        let store_device_result = upsert_store_device(&store_device).await;
        assert_eq!(store_device_result.as_ref().is_ok(), true);
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UnregisterDeviceRequest {
    #[serde(rename = "deviceId")]
    pub device_id: String,
    #[serde(rename = "storeId")]
    pub store_id: String,
}

pub async fn my_handler(event: LambdaEvent<UnregisterDeviceRequest>) -> Result<String, Error> {
    let (request, c) = event.into_parts();
    info!("RequestId: {} unregister device with device_id: {} and store_id: {}", c.request_id, request.device_id, request.store_id);
    let devices_result = get_store_device_by_device_id(&request.device_id).await;
    if devices_result.is_err() {
        error!("RequestId: {} error fetching device with device_id: {}. Error: {}", c.request_id, request.device_id, devices_result.as_ref().unwrap_err().to_string());
        return Err(Error::from("Generic, unknown error"));
    }
    if devices_result.as_ref().unwrap().is_empty() {
        error!("RequestId: {} device with device_id {} is not exists.", c.request_id, request.device_id);
        return Err(Error::from("Element not found"));
    }

    let cognito_pools = get_cognito_data_ssm(&"SSPUserPoolData".to_string()).await;

    let delete_app_inv_result = delete_application_inventory_item_by_device_id(&request.device_id).await;
    if delete_app_inv_result.is_err() {
        warn!("RequestId: {} error deleting application inventory with device_id: {} and store_id: {}. Error: {}", c.request_id, request.device_id, request.store_id, delete_app_inv_result.as_ref().unwrap_err().to_string());
    }

    let delete_ssm_result = delete_ssm_entries(&request.device_id).await;
    if delete_ssm_result.is_err() {
        warn!("RequestId: {} error deleting ssm parameters with device_id: {} and store_id: {}. Error: {}", c.request_id, request.device_id, request.store_id, delete_ssm_result.as_ref().unwrap_err().to_string());
    }

    let username_ssp = format!("ssp_{}", request.device_id);
    let delete_user_result = delete_user_entries(&username_ssp, &cognito_pools).await;
    if delete_user_result.is_err() {
        warn!("RequestId: {} error deleting user from cognito with username: {} and store_id: {}. Error: {}", c.request_id, &username_ssp, request.store_id, delete_user_result.as_ref().unwrap_err().to_string());
    }

    let username_lense = format!("lense_{}", request.device_id);
    let delete_user_result = delete_user_entries(&username_lense, &cognito_pools).await;
    if delete_user_result.is_err() {
        warn!("RequestId: {} error deleting user from cognito with username: {} and store_id: {}. Error: {}", c.request_id, &username_lense, request.store_id, delete_user_result.as_ref().unwrap_err().to_string());
    }

    let username_lensescreen = format!("lensescreen_{}", request.device_id);
    let delete_user_result = delete_user_entries(&username_lensescreen, &cognito_pools).await;
    if delete_user_result.is_err() {
        warn!("RequestId: {} error deleting user from cognito with username: {} and store_id: {}. Error: {}", c.request_id, &username_lensescreen, request.store_id, delete_user_result.as_ref().unwrap_err().to_string());
    }

    let delete_device_result = delete_store_device_by_id_and_store_id(&request.device_id, &request.store_id).await;
    if delete_device_result.is_err() {
        error!("RequestId: {} error deleting device with device_id: {} and store_id: {}. Error: {}", c.request_id, request.device_id, request.store_id, delete_device_result.as_ref().unwrap_err().to_string());
        return Err(Error::from("Generic, unknown error"));
    }

    Ok("Ok".to_string())
}

async fn delete_ssm_entries(device_id: &String) -> Result<DeleteParametersResult, RusotoError<DeleteParametersError>> {
    let ssm_client = SsmClient::new(Region::ApSoutheast1);
    ssm_client.delete_parameters(DeleteParametersRequest {
        names: vec![
            format!("device_{}_pincode", device_id),
            format!("device_{}_credentials", device_id),
        ]
    }).await
}

async fn delete_user_entries(username: &String, cognito_pools: &Vec<CognitoPoolData>) -> Result<String, Error> {
    let mut users: Vec<User> = vec![];
    if username.starts_with("ssp") {
        let users_result = ssp_users_by_username_from_db(&username).await;
        if users_result.as_ref().is_err() {
            return Err(Error::from(users_result.as_ref().unwrap_err().to_string()));
        }
        users = users_result.as_ref().unwrap().to_owned();
    } else if username.starts_with("lensescreen") {
        let users_result = lensescreen_users_by_username_from_db(&username).await;
        if users_result.as_ref().is_err() {
            return Err(Error::from(users_result.as_ref().unwrap_err().to_string()));
        }
        users = users_result.as_ref().unwrap().to_owned();
    } else if username.starts_with("lense") {
        let users_result = lense_users_by_username_from_db(&username).await;
        if users_result.as_ref().is_err() {
            return Err(Error::from(users_result.as_ref().unwrap_err().to_string()));
        }
        users = users_result.as_ref().unwrap().to_owned();
    };
    for user in users {
        if user.user_type == "lense" {
            let lensebar_configuration_entitlement = user.entitlements.iter().find(|e| &e.entitlement_type == "LENSE_BAR_CONFIGURATION_ID");
            let lensebar_configuration_id = lensebar_configuration_entitlement.as_ref().unwrap_or(&&Entitlement { uuid: "0".to_string(), entitlement_type: "UNDEFINED".to_string() }).uuid.to_owned();
            let delete_lensebar_configuration_result = delete_lense_bar_configuration(&lensebar_configuration_id).await;
            if delete_lensebar_configuration_result.as_ref().is_err() {
                return Err(Error::from(delete_lensebar_configuration_result.as_ref().unwrap_err().to_string()));
            }
        }
        let delete_user_result = delete_user_by_id(&user.id).await;
        if delete_user_result.as_ref().is_err() {
            return Err(Error::from(delete_user_result.as_ref().unwrap_err().to_string()));
        }
    }
    for cognito_pool in cognito_pools {
        let delete_user_pool_result = delete_user_with_pool_id(&username, &cognito_pool.pool_id).await;
        if delete_user_pool_result.as_ref().is_err() {
            return Err(Error::from(delete_user_pool_result.as_ref().unwrap_err().to_string()));
        }
    }
    Ok("Ok".to_string())
}

async fn get_cognito_data_ssm(name: &String) -> Vec<CognitoPoolData> {
    let ssm_client = SsmClient::new(Region::ApSoutheast1);
    ssm_client.get_parameters(GetParametersRequest {
        names: vec![name.to_owned()],
        with_decryption: Some(true),
    })
        .await
        .unwrap()
        .parameters
        .unwrap_or_else(|| vec![])
        .into_iter()
        .filter(|param| param.value.is_some())
        .map(|param| serde_json::from_str(param.value.unwrap().as_str()).unwrap())
        .collect::<Vec<CognitoPoolData>>()
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct CognitoPoolData {
    #[serde(rename = "poolId")]
    pub pool_id: String,
    #[serde(rename = "clientAppId")]
    pub client_app_id: String,
    #[serde(rename = "fedPoolId")]
    pub fed_pool_id: String,
    #[serde(rename = "customDomain")]
    pub custom_domain: String,
    pub region: String,
    #[serde(rename = "secretKey")]
    pub secret_key: String,
    pub provider: String,
}