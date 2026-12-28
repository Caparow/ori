use axum::{
    body::Body,
    extract::{ConnectInfo, Request, connect_info::Connected},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    serve::{IncomingStream, Listener},
};
use futures_util::{StreamExt, future::BoxFuture, stream};
use std::{
    io,
    net::SocketAddr,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context, Poll},
};
use tokio::{
    io::{AsyncRead, Join, ReadBuf, join},
    net::{
        TcpListener,
        tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
    sync::watch,
};

pub(super) async fn stopped(stop: &mut watch::Receiver<bool>) {
    let _ = stop.wait_for(|v| *v).await;
}

pub(crate) struct ServerSocket(pub TcpListener, pub watch::Receiver<bool>);

#[derive(Clone, Default)]
pub(crate) struct Dispatched(Arc<AtomicBool>);

impl Connected<IncomingStream<'_, ServerSocket>> for Dispatched {
    fn connect_info(stream: IncomingStream<'_, ServerSocket>) -> Self {
        stream.io().reader().dispatched.clone()
    }
}

pub(crate) struct Reader<R> {
    socket: R,
    dispatched: Dispatched,
    stop: Option<BoxFuture<'static, ()>>,
}

impl<R> Reader<R> {
    fn new(socket: R, mut stopping: watch::Receiver<bool>) -> Self {
        Self {
            socket,
            dispatched: Dispatched::default(),
            stop: Some(Box::pin(async move { stopped(&mut stopping).await })),
        }
    }
}

impl Listener for ServerSocket {
    type Io = Join<Reader<OwnedReadHalf>, OwnedWriteHalf>;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, SocketAddr) {
        let (stream, peer) = Listener::accept(&mut self.0).await;
        let (socket, writer) = stream.into_split();
        let reader = Reader::new(socket, self.1.clone());
        (join(reader, writer), peer)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.0.local_addr()
    }
}

impl<R: AsyncRead + Unpin> AsyncRead for Reader<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        // Hyper drains active requests and closes idle keepalives, but waits for the first header.
        if !self.dispatched.0.load(Ordering::Acquire)
            && self
                .stop
                .as_mut()
                .is_none_or(|stop| stop.as_mut().poll(cx).is_ready())
        {
            self.stop = None;
            return Poll::Ready(Ok(()));
        }
        Pin::new(&mut self.socket).poll_read(cx, buf)
    }
}

pub(super) async fn admit(
    ConnectInfo(dispatched): ConnectInfo<Dispatched>,
    axum::Extension(stop): axum::Extension<watch::Receiver<bool>>,
    request: Request,
    next: Next,
) -> Response {
    dispatched.0.store(true, Ordering::Release);
    if *stop.borrow() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    let request = request.map(|body| {
        let frames = body.into_data_stream();
        Body::from_stream(stream::unfold(Some((frames, stop)), |state| async move {
            let (mut frames, mut stop) = state?;
            tokio::select! {
                biased;
                // EOF could turn a valid JSON prefix into an admitted mutation.
                _ = stopped(&mut stop) => Some((Err(axum::Error::new(io::Error::from(io::ErrorKind::Interrupted))), None)),
                frame = frames.next() => Some((frame?, Some((frames, stop)))),
            }
        }))
    });
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncReadExt;

    #[tokio::test]
    async fn dispatched_request_retains_its_reader_during_drain() -> io::Result<()> {
        let (stop, receiver) = watch::channel(false);
        let mut stream = Reader::new(tokio::io::repeat(1), receiver);
        stream.dispatched.0.store(true, Ordering::Release);
        stop.send_replace(true);
        assert_eq!(stream.read(&mut [0]).await?, 1);
        assert!(!stop.is_closed());
        drop(stream);
        stop.closed().await;
        Ok(())
    }

    #[tokio::test]
    async fn late_connection_stays_at_eof_after_shutdown() -> io::Result<()> {
        let (stop, _) = watch::channel(false);
        stop.send_replace(true);
        let mut stream = Reader::new(tokio::io::repeat(1), stop.subscribe());
        for _ in 0..2 {
            assert_eq!(stream.read(&mut [0]).await?, 0);
        }
        Ok(())
    }
}
