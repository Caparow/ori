

pub trait IBaboonServiceRt {
    fn pure<L: 'static, R>(&self, value: R) -> Result<R, L>;
    fn fail<L: 'static, R>(&self, error: L) -> Result<R, L>;
    async fn left_map<A: 'static, B, C: 'static, Fut: std::future::Future<Output = C>, F: FnOnce(A) -> Fut>(&self, value: Result<B, A>, f: F) -> Result<B, C>;
    async fn flat_map<A: 'static, B, C, Fut: std::future::Future<Output = Result<C, A>>, F: FnOnce(B) -> Fut>(&self, value: Result<B, A>, f: F) -> Result<C, A>;
}

pub struct BaboonServiceRtDefault;

impl IBaboonServiceRt for BaboonServiceRtDefault {
    fn pure<L: 'static, R>(&self, value: R) -> Result<R, L> { Ok(value) }
    fn fail<L: 'static, R>(&self, error: L) -> Result<R, L> { Err(error) }
    async fn left_map<A: 'static, B, C: 'static, Fut: std::future::Future<Output = C>, F: FnOnce(A) -> Fut>(&self, value: Result<B, A>, f: F) -> Result<B, C> {
        match value {
            Err(a) => Err(f(a).await),
            Ok(b) => Ok(b),
        }
    }
    async fn flat_map<A: 'static, B, C, Fut: std::future::Future<Output = Result<C, A>>, F: FnOnce(B) -> Fut>(&self, value: Result<B, A>, f: F) -> Result<C, A> {
        match value {
            Err(a) => Err(a),
            Ok(b) => f(b).await,
        }
    }
}