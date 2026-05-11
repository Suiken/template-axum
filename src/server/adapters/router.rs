use super::State;


#[derive(Clone)]
pub struct Router(pub axum::Router);

impl Router {
    pub fn new(state: State) -> Self {
        let router = axum::Router::new()
            .with_state(state);

        Self(router)
    }

    pub fn into_inner(self) -> axum::Router {
        self.0
    }
}