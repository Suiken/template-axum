pub trait Server: Sized {
    async fn setup() -> anyhow::Result<Self>;
    async fn start(self) -> anyhow::Result<()>;
}