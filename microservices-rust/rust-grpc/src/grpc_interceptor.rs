use tonic::{Request, Status};

pub fn logging_interceptor(req: Request<()>) -> Result<Request<()>, Status> {
    tracing::info!("gRPC request: {:?}", req.metadata());
    Ok(req)
}
