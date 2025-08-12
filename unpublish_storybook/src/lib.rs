use lambda_runtime::{Context, Error};
use log::{error, info};
use storybook_cloudsearch_dao::add_storybook_to_cloudsearch;
use storybook_dao::{get_latest_activated_version, get_latest_published_version, get_storybook_by_id_and_version, unpublish_storybook};
use storybook_dto::Storybook;

#[cfg(test)]
mod tests {
    use crate::my_handler;
    use lambda_runtime::Context;
    use entitlement_dao::entitlements_by_context_and_uuid;
    use storybook_dao::get_storybook_by_id_and_version;

    #[tokio::test]
    async fn my_handler_test() {
        let id = "fb0cbe19-6390-43d9-95e0-5d4d869f4d33".to_string();
        let handler_result = my_handler(id.to_string(), Context::default()).await;
        assert_eq!(handler_result.is_ok(), true);

        let entitlements_result = entitlements_by_context_and_uuid(&"STORYBOOK".to_string(), &id).await;
        assert_eq!(entitlements_result.is_ok(), true);

        let entitlements = entitlements_result.unwrap();
        assert_eq!(entitlements.is_empty(), true);

        let storybook_result = get_storybook_by_id_and_version(&id, None).await;
        assert_eq!(storybook_result.is_ok(), true);

        let storybook_option = storybook_result.unwrap();
        assert_eq!(storybook_option.is_some(), true);

        let storybook = storybook_option.unwrap();
        assert_ne!(storybook.status, "published".to_string());
        assert_eq!(storybook.published_by.is_none(), true);
        assert_eq!(storybook.published_at.is_none(), true);

        let last_version = storybook.available_versions.as_ref().unwrap().last().unwrap();
        assert_ne!(last_version.status, "published".to_string());
        assert_eq!(last_version.published_by.is_none(), true);
        assert_eq!(last_version.published_at.is_none(), true);

        let available_versions = storybook.available_versions.as_ref().unwrap();
        let mut latest_nondraft_version= None;
        for version in available_versions {
            if version.status != "draft".to_string() {
                latest_nondraft_version = Some(version.clone());
            }
        }
        assert_eq!(latest_nondraft_version.is_some(), true);
        let latest_nondraft_version = latest_nondraft_version.unwrap();
        assert_eq!(latest_nondraft_version.status, "activated".to_string());
        assert_eq!(latest_nondraft_version.published_by.is_none(), true);
        assert_eq!(latest_nondraft_version.published_at.is_none(), true);
    }
}

pub async fn my_handler(id: String, c: Context) -> Result<String, Error> {
    info!("RequestId: {} unpublishing storybook with id {}", &c.request_id, &id);
    let storybook_result = unpublish_storybook(&id).await;
    if let Err(e) = storybook_result.as_ref() {
        error!("RequestId: {} error when unpublishing a storybook with id {}", &c.request_id, &id);
        error!("RequestId: {} Error: {}", &c.request_id, e.to_string());
        return Err(Error::from("Generic unknown error".to_string()));
    }

    let storybook_result = get_storybook_by_id_and_version(&id, None).await;
    if let Err(e) = storybook_result.as_ref() {
        error!("RequestId: {} error when getting a storybook with id {}", &c.request_id, &id);
        error!("RequestId: {} Error: {}", &c.request_id, e.to_string());
        return Err(Error::from("Generic unknown error".to_string()));
    }
    let storybook = storybook_result.unwrap().unwrap();

    update_cloudsearch_domain(&storybook, &c.request_id).await;
    Ok("OK".to_string())
}

async fn update_cloudsearch_domain(storybook: &Storybook, request_id: &String) {
    let latest_activated_version = get_latest_activated_version(&storybook);
    let latest_published_version = get_latest_published_version(&storybook);

    info!("RequestId: {} updating storybook to cloudsearch. Activated version: {:?}, Published version: {:?}, Storybook data: {:?}", &request_id, &latest_activated_version, &latest_published_version, &storybook);
    let add_storybook_search_result = add_storybook_to_cloudsearch(&storybook, latest_activated_version, latest_published_version).await;
    if let Err(_e) = add_storybook_search_result.as_ref() {
        error!("RequestId: {} error when adding a storybook with id {} and version {} to cloudsearch", &request_id, &storybook.id, &storybook.version.unwrap());
        error!("RequestId: {} Error: {}", &request_id, add_storybook_search_result.as_ref().unwrap_err().to_string());
        return;
    }

    let upload_response = add_storybook_search_result.unwrap();
    if upload_response.adds.as_ref().is_none() || upload_response.adds.as_ref().unwrap() == &0 {
        error!("RequestId: {} error when updating storybook with id {} to cloudsearch", &request_id, &storybook.id);
        error!("RequestId: {} 0 document updated to cloudsearch", &request_id);
        return;
    }
    info!("RequestId: {} updated storybook to cloudsearch. Cloudsearch response: {:?}", &request_id, &upload_response);
}