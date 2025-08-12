use lambda_runtime::{Context, Error};
use log::{error, info};
use serde::{Deserialize, Serialize};
use storybook_cloudsearch_dao::add_storybook_to_cloudsearch;
use storybook_dao::{get_latest_activated_version, get_latest_published_version, update_storybook_attributes};

#[cfg(test)]
mod tests {
    use crate::{my_handler, Request};
    use lambda_runtime::Context;
    use storybook_dao::{activate_storybook_version, upsert_storybook};
    use storybook_dto::Storybook;

    #[tokio::test]
    async fn my_handler_test() {
        let id = "4e7fbcbb-5b13-435f-964e-a43bfe6d9e70";
        let storybook = format!(r##"{{
    "id": "{}",
    "brand": "65c50009-143d-4325-a40a-78aebff5e43b",
    "title": "Test Storybook",
    "subtitle": "Test Subtitle",
    "settings": "color:#ff0000",
    "status": "draft",
    "pages": [
        {{
            "id": "28afdc90-f12c-4def-807b-9dee667fda6b",
            "title": "Page name",
            "subtitle": "page subtitle",
            "settings": "color:#ff0000",
            "duration": 1,
            "bucket": "inspify-asset",
            "pageType": "pdf"
        }},
        {{
            "id": "28afdc90-f12c-4def-807b-9dee667fda6b",
            "title": "Page name",
            "subtitle": "page subtitle",
            "settings": "color:#ff0000",
            "pageType": "product"
        }}
    ],
    "visibility": "private",
    "visibilityScope": ["jamal"],
    "createdBy": "jamal",
    "createdAt": "",
    "modifiedBy": "",
    "modifiedAt": "",
	"version": 1,
	"availableVersions": [
	  {{"version": 1, "status": "draft"}}
	]
}}"##, id);
        let storybook: Storybook = serde_json::from_str(&storybook).unwrap();
        let upsert_result = upsert_storybook(&storybook).await;
        assert_eq!(upsert_result.is_ok(), true);

        let activate_result = activate_storybook_version(&storybook.id, &storybook.created_by).await;
        assert_eq!(activate_result.is_ok(), true);

        let request = Request {
            id: storybook.id.to_string(),
            tags: vec!["tag1".to_string(), "tag2".to_string()],
            visibility: "team".to_string(),
            visibility_scope: vec!["054e65d5-d7c4-42e9-9810-a831a8fab916".to_string()]
        };
        let handler_result = my_handler(request, Context::default()).await;
        assert_eq!(handler_result.is_ok(), true);
    }
}

pub async fn my_handler(request: Request, c: Context) -> Result<String, Error> {
    info!("RequestId: {} update storybook attributes with id {}", &c.request_id, &request.id);
    let update_result = update_storybook_attributes(&request.id, &request.tags, &request.visibility, &request.visibility_scope, &request.created_by).await;
    if let Err(e) = update_result {
        error!("RequestId: {} error when updating storybook attributes with id {}", &c.request_id, &request.id);
        error!("RequestId: {} Error: {}", &c.request_id, e);
        return Err(Error::from("Generic unknown error"));
    }

    let storybook = update_result.unwrap();
    let latest_activated_version = get_latest_activated_version(&storybook);
    let latest_published_version = get_latest_published_version(&storybook);
    let add_result = add_storybook_to_cloudsearch(&storybook, latest_activated_version, latest_published_version).await;
    if let Err(e) = add_result {
        error!("RequestId: {} error when adding storybook with id {} to cloudsearch", &c.request_id, &storybook.id);
        error!("RequestId: {} Error: {}", &c.request_id, e);
        return Err(Error::from("Generic unknown error"));
    }

    Ok("OK".to_string())
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub id: String,
    pub tags: Vec<String>,
    pub visibility: String,
    pub visibility_scope: Vec<String>,
    pub created_by: String,
}

