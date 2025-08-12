use std::collections::HashMap;
use account_dao::get_account_by_id;
use cognito_dao::get_user;
use common_lambda::{ApiGatewayProxyResponse, APIGatewayV2ProxyRequestEvent, LambdaError, successful_response_from_body};
use entitlement_dao::entitlements_by_uuid_and_context;
use lambda_runtime::{Error, LambdaEvent};
use log::{error, info};
use serde::{Deserialize, Serialize};
use user_entitlement_dao::assign_role_to_user;
use rusoto_cognito_idp::{AdminGetUserResponse, AttributeType};

#[cfg(test)]
mod tests {
    use common_lambda::create_proxy_request;
    use crate::{my_handler, AccountOwnershipTransferRequest, AccountOwnershipTransferResponse};
    use lambda_runtime::{Context, LambdaEvent, Service, service_fn};

    #[tokio::test]
    async fn my_handler_test() {
        let request_body = AccountOwnershipTransferRequest { current_account_owner: "flavio+teststoriez@inspify.com".to_string(), target_account_owner: "flavio+storiez3@inspify.com".to_string() };
        //let request_body = AccountOwnershipTransferRequest { current_account_owner: "flavio+storiez3@inspify.com".to_string(), target_account_owner: "flavio+teststoriez@inspify.com".to_string() };
        let body = serde_json::to_string(&request_body).unwrap();

        let request = create_proxy_request(None, &body);
        let mut service = service_fn(my_handler);
        let handler_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;
        assert_eq!(handler_result.is_ok(), true);
        dbg!(&handler_result);
        let response_body = handler_result.unwrap().body;
        let response: AccountOwnershipTransferResponse = serde_json::from_str(&response_body.unwrap().to_string()).unwrap();
        assert_eq!(response.status, "SUCCESS");
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AccountOwnershipTransferRequest {
    current_account_owner: String,
    target_account_owner: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AccountOwnershipTransferResponse {
    pub account_owner_user: String,
    pub former_owner_user: String,
    pub status: String,
}

pub async fn my_handler(event: LambdaEvent<APIGatewayV2ProxyRequestEvent>) -> Result<ApiGatewayProxyResponse, Error> {
    let (request, c) = event.into_parts();
    let body = request.body.unwrap();

    let account_transfer_request: AccountOwnershipTransferRequest = serde_json::from_str(&body).unwrap();
    info!("RequestId: {} transferring account ownership: {:?}", c.request_id, account_transfer_request);

    let current_owner_cognito_user = get_user(&account_transfer_request.current_account_owner).await.unwrap();
    let target_owner_cognito_user = get_user(&account_transfer_request.target_account_owner).await.unwrap();

    let result = verify_brand_space_and_ownership(&current_owner_cognito_user, &target_owner_cognito_user, &c.request_id).await;
    if !result {
        return Ok(common_lambda::unsuccessful_response_from_body(&LambdaError {
            error_message: "failed to confirm users belong to same space".to_string(),
            error_type: "verify_brand_space_and_ownership".to_string(),
            stack_trace: "".to_string(),
        }));
    }

    let result = add_custom_attributes_to_user(&current_owner_cognito_user, &account_transfer_request.target_account_owner, &c.request_id).await;
    if !result {
        return Ok(common_lambda::unsuccessful_response_from_body(&LambdaError {
            error_message: "failed to update target user".to_string(),
            error_type: "add_custom_attributes_to_user".to_string(),
            stack_trace: "".to_string(),
        }));
    }

    let result = update_account_owner(&current_owner_cognito_user, &target_owner_cognito_user, &c.request_id).await;
    if !result {
        return Ok(common_lambda::unsuccessful_response_from_body(&LambdaError {
            error_message: "failed to update account owner".to_string(),
            error_type: "update_account_owner".to_string(),
            stack_trace: "".to_string(),
        }));
    }

    let result = update_roles(&current_owner_cognito_user, &target_owner_cognito_user, &c.request_id).await;
    if !result {
        return Ok(common_lambda::unsuccessful_response_from_body(&LambdaError {
            error_message: "failed to update account owner".to_string(),
            error_type: "update_account_owner".to_string(),
            stack_trace: "".to_string(),
        }));
    }
    let response_body = serde_json::to_string(&AccountOwnershipTransferResponse {
        account_owner_user: target_owner_cognito_user.username,
        status: "SUCCESS".to_string(),
        former_owner_user: current_owner_cognito_user.username,
    }).unwrap();
    let response = successful_response_from_body(&response_body);
    Ok(response)
}

async fn verify_brand_space_and_ownership(current_owner: &AdminGetUserResponse, target_owner: &AdminGetUserResponse, request_id: &String) -> bool {
    let current_user_option = user_id_from_attribute_list(&current_owner.user_attributes, &request_id).await;
    if current_user_option.as_ref().is_none() {
        error!("RequestId: {} Failed to extract user from user with name {}", request_id, &current_owner.username);
        return false;
    }

    let current_space_option = user_entitlement_scope_by_context(&current_user_option.as_ref().unwrap(), &"USER_SPACE_ACCESS".to_string(), &request_id).await;
    if current_space_option.as_ref().is_none() {
        error!("RequestId: {} Failed to fetch brand scope for user with id {}", request_id, &current_user_option.as_ref().unwrap());
        return false;
    }

    let target_user_option = user_id_from_attribute_list(&target_owner.user_attributes, &request_id).await;
    if target_user_option.as_ref().is_none() {
        error!("RequestId: {} Failed to extract user from user with name {}", request_id, &target_owner.username);
        return false;
    }

    let target_space_option = user_entitlement_scope_by_context(&target_user_option.as_ref().unwrap(), &"USER_SPACE_ACCESS".to_string(), &request_id).await;
    if target_space_option.as_ref().is_none() {
        error!("RequestId: {} Failed to fetch brand scope for user with id {}", request_id, &target_user_option.as_ref().unwrap());
        return false;
    }
    if current_space_option.as_ref().unwrap() != target_space_option.as_ref().unwrap() {
        error!("RequestId: {} spaces for the current and target users are not the same {} {}", request_id, &current_space_option.as_ref().unwrap(), &target_space_option.as_ref().unwrap());
        return false;
    }

    let current_role_option = user_entitlement_scope_by_context(&current_user_option.as_ref().unwrap(), &"USER_ENTITLEMENTS".to_string(), &request_id).await;
    if current_role_option.as_ref().is_none() {
        error!("RequestId: {} Failed to fetch role scope for user with id {}", request_id, &current_user_option.as_ref().unwrap());
        return false;
    }

    let roles = role_dao::roles_by_ids(&vec![current_role_option.as_ref().unwrap().clone()]).await;
    let owner_roles = roles.into_iter().filter(|role| role.name.to_lowercase().contains("owner")).collect::<Vec<_>>();
    if owner_roles.is_empty() {
        error!("RequestId: {} Failed to ascertain ownership for role with id {}", request_id, &current_role_option.as_ref().unwrap());
        return false;
    }

    true
}

async fn user_entitlement_scope_by_context(user_id: &String, context: &String, request_id: &String) -> Option<String> {
    let user_entitlement_result = entitlements_by_uuid_and_context(&user_id, &context).await;
    if let Err(e) = user_entitlement_result.as_ref() {
        error!("RequestId: {} Failed to fetch entitlements for user_id {} and context {}", request_id, &user_id, &context);
        error!("RequestId: {} Error {}", request_id, e.to_string());
        return None;
    }

    let entitlements_option = user_entitlement_result.as_ref().unwrap().clone();
    let entitlement_option = entitlements_option.first();
    if entitlement_option.as_ref().is_none() {
        error!("RequestId: {} could not extract entitlement", request_id);
        return None;
    }
    let entitlement = entitlement_option.unwrap().clone();
    let scope_detail_option = entitlement.scope_details.first();
    if scope_detail_option.is_none() {
        error!("RequestId: {} could not extract scope detail from entitlement {:?}", request_id, &user_entitlement_result.as_ref().unwrap());
        return None;
    }

    Some(scope_detail_option.unwrap().clone())
}

async fn update_roles(current_owner: &AdminGetUserResponse, target_owner: &AdminGetUserResponse, request_id: &String) -> bool {
    let user_attributes_owner = current_owner.user_attributes.clone();
    let account_id_option = user_attribute_from_attribute_list(&"custom:account_id".to_string(), &user_attributes_owner);
    if account_id_option.as_ref().is_none() {
        error!("RequestId: {} Failed to fetch custom accountId from cognito user with name {}", request_id, &current_owner.username);
        return false;
    }
    let account_id = account_id_option.unwrap_or(String::default()).clone();
    let account_result = get_account_by_id(&account_id).await;
    if let Err(e) = account_result {
        error!("RequestId: {} Failed to fetch account with id {}", request_id, &account_id);
        error!("RequestId: {} Error {}", request_id, e.to_string());
        return false;
    }
    let account_option = account_result.unwrap();
    if account_option.as_ref().is_none() {
        error!("RequestId: {} Failed to fetch account with id {}", request_id, &account_id);
        return false;
    }
    let stripe_product = account_option.unwrap().stripe_product;

    let owner_role_id_option = role_dao::get_role_id_by_product_and_role_from_ssm(&stripe_product, &"owner".to_string()).await;
    if owner_role_id_option.as_ref().is_none() {
        error!("RequestId: {} Failed to fetch role_id for product {} and role", request_id, &account_id);
        return false;
    }

    let admin_role_id_option = role_dao::get_role_id_by_product_and_role_from_ssm(&stripe_product, &"admin".to_string()).await;
    if admin_role_id_option.as_ref().is_none() {
        error!("RequestId: {} Failed to fetch role_id for product {} and role", request_id, &account_id);
        return false;
    }

    let target_user_option = user_id_from_attribute_list(&target_owner.user_attributes, &request_id).await;
    if target_user_option.as_ref().is_none() {
        error!("RequestId: {} Failed to extract user from user with name {}", request_id, &target_owner.username);
        return false;
    }
    let target_entitlements_result = assign_role_to_user(&target_user_option.as_ref().unwrap(), &owner_role_id_option.unwrap()).await;
    if let Err(e) = &target_entitlements_result {
        error!("RequestId: {} Failed to create assign role to user with id {}", request_id, &target_user_option.unwrap());
        error!("RequestId: {} Error {}", request_id, e.to_string());
        return false;
    }

    let current_user_option = user_id_from_attribute_list(&current_owner.user_attributes, &request_id).await;
    if current_user_option.as_ref().is_none() {
        error!("RequestId: {} Failed to extract user from user with name {}", request_id, &current_owner.username);
        return false;
    }
    let current_entitlements_result = assign_role_to_user(&current_user_option.as_ref().unwrap(), &admin_role_id_option.unwrap()).await;
    if let Err(e) = &current_entitlements_result {
        error!("RequestId: {} Failed to create assign role to user with id {}", request_id, &current_user_option.as_ref().unwrap());
        error!("RequestId: {} Error {}", request_id, e.to_string());
        return false;
    }
    true
}

async fn add_custom_attributes_to_user(current_owner: &AdminGetUserResponse, target_owner: &String, request_id: &String) -> bool {
    let user_attributes = current_owner.user_attributes.clone();
    let account_id_option = user_attribute_from_attribute_list(&"custom:account_id".to_string(), &user_attributes);
    let price_id_option = user_attribute_from_attribute_list(&"custom:price_id".to_string(), &user_attributes);
    let mut attributes = HashMap::new();

    if account_id_option.as_ref().is_some() {
        let account_id = account_id_option.unwrap_or(String::default()).clone();
        attributes.insert("custom:account_id".to_string(), account_id);
    }
    if price_id_option.as_ref().is_some() {
        let price_id = price_id_option.unwrap_or(String::default());
        attributes.insert("custom:price_id".to_string(), price_id);
    }

    let update_user_attributes_response = cognito_dao::update_user_attributes(&target_owner, attributes).await;
    if let Err(e) = update_user_attributes_response {
        error!("RequestId: {} Failed to user attributes for {}", request_id, &target_owner);
        error!("RequestId: {} Error {}", request_id, e.to_string());
        return false;
    }
    true
}

async fn update_account_owner(current_owner: &AdminGetUserResponse, target_owner: &AdminGetUserResponse, request_id: &String) -> bool {
    let user_attributes_owner = current_owner.user_attributes.clone();
    let account_id_option = user_attribute_from_attribute_list(&"custom:account_id".to_string(), &user_attributes_owner);

    let user_attributes_target = target_owner.user_attributes.clone();
    let sub_option = user_attribute_from_attribute_list(&"sub".to_string(), &user_attributes_target);

    let sub = sub_option.unwrap_or_default();
    let user_result = user_dao::users_by_sub_from_db(&sub).await;
    if let Err(e) = user_result {
        error!("RequestId: {} Failed to fetch user with sub {}", request_id, &sub);
        error!("RequestId: {} Error {}", request_id, e.to_string());
        return false;
    }
    let users = user_result.unwrap_or_default();
    let user_option = users.first();

    if user_option.is_some() {
        let user = user_option.unwrap();
        let user_id = user.id.clone();
        if account_id_option.as_ref().is_some() {
            let account_id = account_id_option.unwrap_or(String::default()).clone();
            let account_result = get_account_by_id(&account_id).await;
            if let Err(e) = account_result {
                error!("RequestId: {} Failed to fetch account with id {}", request_id, &account_id);
                error!("RequestId: {} Error {}", request_id, e.to_string());
                return false;
            }
            let account_option = account_result.unwrap();

            if account_option.is_some() {
                let mut account = account_option.unwrap();
                account.contact_id = user_id;
                let account_update_result = account_dao::upsert_account(&mut account).await;
                if let Err(e) = account_update_result {
                    error!("RequestId: {} Failed to update account with id {}", request_id, &account_id);
                    error!("RequestId: {} Error {}", request_id, e.to_string());
                    return false;
                }
            }
        }
    }
    true
}

fn user_attribute_from_attribute_list(name: &String, user_attributes: &Option<Vec<AttributeType>>) -> Option<String> {
    user_attributes
        .clone()
        .unwrap_or(vec![])
        .into_iter()
        .find(|attribute| &attribute.name == name)
        .unwrap()
        .value
}

async fn user_id_from_attribute_list(user_attributes: &Option<Vec<AttributeType>>, request_id: &String) -> Option<String> {
    let sub_option = user_attribute_from_attribute_list(&"sub".to_string(), &user_attributes);
    let sub = sub_option.unwrap_or_default();
    let user_result = user_dao::users_by_sub_from_db(&sub).await;
    if let Err(e) = user_result {
        error!("RequestId: {} Failed to fetch user with sub {}", request_id, &sub);
        error!("RequestId: {} Error {}", request_id, e.to_string());
        return None;
    }
    let users = user_result.unwrap_or_default();
    let user_option = users.first();
    if user_option.is_none() {
        return None;
    }
    let user = user_option.unwrap();
    Some(user.id.clone())
}