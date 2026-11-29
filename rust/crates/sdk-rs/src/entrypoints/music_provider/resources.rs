use super::__bindings::exports::crafix::music_provider::playback;
use super::{ErrorCode, ProviderError, ProviderResult};
use std::cell::RefCell;

pub trait EncodedStream: 'static {
    fn read(&mut self, max_bytes: u32) -> ProviderResult<Option<Vec<u8>>>;
    fn close(&mut self) -> ProviderResult<()>;
}

pub trait RandomAccessReader: 'static {
    fn content_length(&mut self) -> ProviderResult<u64>;
    fn read_at(&mut self, offset: u64, max_bytes: u32) -> ProviderResult<Vec<u8>>;
    fn close(&mut self) -> ProviderResult<()>;
}

fn closed() -> ProviderError {
    ProviderError {
        code: ErrorCode::InvalidData,
        message: "resource is closed".into(),
        retryable: false,
        retry_after_ms: None,
    }
}

pub struct StreamResource(RefCell<Option<Box<dyn EncodedStream>>>);
pub struct ReaderResource(RefCell<Option<Box<dyn RandomAccessReader>>>);

impl StreamResource {
    pub(crate) fn new(stream: Box<dyn EncodedStream>) -> Self {
        Self(RefCell::new(Some(stream)))
    }
}
impl ReaderResource {
    pub(crate) fn new(reader: Box<dyn RandomAccessReader>) -> Self {
        Self(RefCell::new(Some(reader)))
    }
}

impl playback::GuestEncodedStream for StreamResource {
    fn read(&self, max_bytes: u32) -> Result<Option<Vec<u8>>, playback::ProviderError> {
        self.0
            .borrow_mut()
            .as_mut()
            .ok_or_else(closed)
            .and_then(|stream| stream.read(max_bytes))
            .map_err(Into::into)
    }
    fn close(&self) -> Result<(), playback::ProviderError> {
        self.0
            .borrow_mut()
            .take()
            .map_or(Ok(()), |mut stream| stream.close())
            .map_err(Into::into)
    }
}
impl Drop for StreamResource {
    fn drop(&mut self) {
        if let Some(mut stream) = self.0.get_mut().take() {
            if let Err(error) = stream.close() {
                super::host::report_cleanup_error("encoded stream", &error);
            }
        }
    }
}
impl playback::GuestRandomAccessReader for ReaderResource {
    fn content_length(&self) -> Result<u64, playback::ProviderError> {
        self.0
            .borrow_mut()
            .as_mut()
            .ok_or_else(closed)
            .and_then(|reader| reader.content_length())
            .map_err(Into::into)
    }
    fn read_at(&self, offset: u64, max_bytes: u32) -> Result<Vec<u8>, playback::ProviderError> {
        self.0
            .borrow_mut()
            .as_mut()
            .ok_or_else(closed)
            .and_then(|reader| reader.read_at(offset, max_bytes))
            .map_err(Into::into)
    }
    fn close(&self) -> Result<(), playback::ProviderError> {
        self.0
            .borrow_mut()
            .take()
            .map_or(Ok(()), |mut reader| reader.close())
            .map_err(Into::into)
    }
}
impl Drop for ReaderResource {
    fn drop(&mut self) {
        if let Some(mut reader) = self.0.get_mut().take() {
            if let Err(error) = reader.close() {
                super::host::report_cleanup_error("random access reader", &error);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use playback::{GuestEncodedStream, GuestRandomAccessReader};
    use std::{cell::Cell, rc::Rc};

    struct Bytes {
        closed: Rc<Cell<u32>>,
        fail_close: bool,
    }
    impl EncodedStream for Bytes {
        fn read(&mut self, max_bytes: u32) -> ProviderResult<Option<Vec<u8>>> {
            Ok(Some(b"abcdef"[..max_bytes.min(6) as usize].to_vec()))
        }
        fn close(&mut self) -> ProviderResult<()> {
            self.closed.set(self.closed.get() + 1);
            if self.fail_close {
                Err(closed())
            } else {
                Ok(())
            }
        }
    }
    impl RandomAccessReader for Bytes {
        fn content_length(&mut self) -> ProviderResult<u64> {
            Ok(6)
        }
        fn read_at(&mut self, offset: u64, max_bytes: u32) -> ProviderResult<Vec<u8>> {
            let start = offset.min(6) as usize;
            Ok(b"abcdef"[start..(start + max_bytes as usize).min(6)].to_vec())
        }
        fn close(&mut self) -> ProviderResult<()> {
            EncodedStream::close(self)
        }
    }
    #[test]
    fn stream_close_is_observable_and_prevents_reads_without_repeating_cleanup() {
        let closed = Rc::new(Cell::new(0));
        let stream = StreamResource::new(Box::new(Bytes {
            closed: closed.clone(),
            fail_close: true,
        }));
        assert_eq!(stream.read(2).unwrap(), Some(b"ab".to_vec()));
        assert!(stream.close().is_err());
        assert!(stream.read(2).is_err());
        assert!(stream.close().is_ok());
        drop(stream);
        assert_eq!(closed.get(), 1);
    }
    #[test]
    fn reader_keeps_offsets_and_closes_once_when_dropped() {
        let closed = Rc::new(Cell::new(0));
        let reader = ReaderResource::new(Box::new(Bytes {
            closed: closed.clone(),
            fail_close: false,
        }));
        assert_eq!(reader.content_length().unwrap(), 6);
        assert_eq!(reader.read_at(2, 3).unwrap(), b"cde");
        drop(reader);
        assert_eq!(closed.get(), 1);
    }
    #[test]
    fn closing_reader_then_dropping_does_not_repeat_cleanup() {
        let closed = Rc::new(Cell::new(0));
        let reader = ReaderResource::new(Box::new(Bytes {
            closed: closed.clone(),
            fail_close: false,
        }));
        reader.close().unwrap();
        assert!(reader.content_length().is_err());
        drop(reader);
        assert_eq!(closed.get(), 1);
    }
}
