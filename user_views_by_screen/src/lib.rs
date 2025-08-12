use lambda_runtime::{Error, LambdaEvent};
use log::{self, error, info};
use storybook_analytics_dao::user_views_by_screen;
use storybook_analytics_dto::UserScreenView;
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests {
    use crate::{my_handler, UserScreenViewRequest};
    use lambda_runtime::{Context, LambdaEvent, Service, service_fn};

    #[tokio::test]
    async fn my_handler_test() {
        let mut service = service_fn(my_handler);
        let storybook_id = "b99f97d3-e08e-4e2e-8656-e5bf76ba8a62".to_string();
        let page_id = "9c81eb73-04e9-44d9-b37b-afed260654a0".to_string();
        let request = UserScreenViewRequest {
            storybook_id,
            page_id,
        };
        let user_screen_views_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;

        assert_eq!(user_screen_views_result.as_ref().is_ok(), true);
        assert_ne!(&user_screen_views_result.as_ref().unwrap().len(), &0usize);
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserScreenViewRequest {
    #[serde(rename = "storybookId")]
    pub storybook_id: String,
    #[serde(rename = "pageId")]
    pub page_id: String,
}

// get all user views by scene
pub async fn my_handler(event: LambdaEvent<UserScreenViewRequest>) -> Result<Vec<UserScreenView>, Error> {
    let (request, c) = event.into_parts();
    info!("RequestId: {} fetching user screen views by storybook_id: {} and page number: {}", c.request_id, request.storybook_id, request.page_id);

    // result views
    let screen_view_result = user_views_by_screen(&request.storybook_id, &request.page_id).await;
    if let Err(e) = screen_view_result {
        error!("RequestId: {} Failed to retrieve user screen views for storybook with id {} and  page number {}", c.request_id, &request.storybook_id, &request.page_id);
        error!("RequestId: {} Error: {}", c.request_id, e);
        return Err(Error::from("Generic, unknown error"));
    }
    Ok(screen_view_result.unwrap())
}
