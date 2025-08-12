use lambda_runtime::{Error, LambdaEvent};
use log::{error, info};
use serde::{Deserialize, Serialize};
use scene_cloudsearch_dao::add_scene_to_cloudsearch;
use scene_dao::update_scene_attributes;

#[cfg(test)]
mod tests {
    use crate::{my_handler, Request};
    use lambda_runtime::{Context, LambdaEvent, Service, service_fn};
    use scene_dao::{activate_scene, upsert_scene};
    use scene_dto::{Content, Scene, Version};

    #[tokio::test]
    async fn my_handler_test() {
        let scene = Scene {
            id: "c1a3c18e-b629-4bdd-b25e-9b68d607d118".to_string(),
            content: Content {
                name: "Test name".to_string(),
                description: "Test description".to_string(),
                title: "Test title".to_string(),
                subtitle: "Test subtitle".to_string(),
                settings: "".to_string(),
                url: None,
                thumbnail: None,
                overlay: None,
                visibility: "private".to_string(),
                visibility_scope: vec![],
            },
            keys: vec![],
            tags: vec![],
            created_by: "jamal".to_string(),
            created_at: "2022-02-22T22:02:22.020Z".to_string(),
            modified_by: "jamal".to_string(),
            modified_at: "2022-02-22T22:02:22.020Z".to_string(),
            activated_by: None,
            activated_at: None,
            status: "draft".to_string(),
            version: 1,
            scene_type: "scene".to_string(),
            available_versions: vec![
                Version {
                    version: 1,
                    version_id: None,
                    status: "draft".to_string(),
                    activated_by: None,
                    activated_at: None,
                }
            ],
        };

        let upsert_result = upsert_scene(&scene).await;
        assert_eq!(upsert_result.is_ok(), true);

        let activate_result = activate_scene(&scene.id, &scene.created_by).await;
        assert_eq!(activate_result.is_ok(), true);

        let request = Request {
            id: scene.id.to_string(),
            tags: vec!["tag1".to_string(), "tag2".to_string()],
            visibility: "team".to_string(),
            visibility_scope: vec!["054e65d5-d7c4-42e9-9810-a831a8fab916".to_string()],
        };

        let mut service = service_fn(my_handler);
        let handler_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;
        assert_eq!(handler_result.is_ok(), true);
    }
}

pub async fn my_handler(event: LambdaEvent<Request>) -> Result<String, Error> {
    let (request, c) = event.into_parts();
    info!("RequestId: {} update scene attributes with id {}", &c.request_id, &request.id);
    let update_result = update_scene_attributes(&request.id, &request.tags, &request.visibility, &request.visibility_scope, &request.created_by).await;
    if let Err(e) = update_result {
        error!("RequestId: {} error when updating scene attributes with id {}", &c.request_id, &request.id);
        error!("RequestId: {} Error: {}", &c.request_id, e);
        return Err(Error::from("Generic unknown error"));
    }

    let scene = update_result.unwrap();
    let add_result = add_scene_to_cloudsearch(&scene).await;
    if let Err(e) = add_result {
        error!("RequestId: {} error when adding scene with id {} to cloudsearch", &c.request_id, &scene.id);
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

