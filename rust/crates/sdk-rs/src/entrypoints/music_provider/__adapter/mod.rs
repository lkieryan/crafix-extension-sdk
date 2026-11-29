use super::__bindings as wire;
use super::*;
use std::{cell::RefCell, marker::PhantomData};
use wire::exports::crafix::music_provider::{playback, provider as guest};

mod provider;
mod runtime;
mod setup;

pub struct Component<P>(PhantomData<P>);
pub struct SetupResource(RefCell<Box<dyn SetupSession>>);
pub struct RuntimeResource(RefCell<Box<dyn Runtime>>);

impl Drop for SetupResource {
    fn drop(&mut self) {
        self.0.get_mut().close();
    }
}
impl Drop for RuntimeResource {
    fn drop(&mut self) {
        self.0.get_mut().close();
    }
}
impl<P: MusicProvider> playback::Guest for Component<P> {
    type EncodedStream = super::resources::StreamResource;
    type RandomAccessReader = super::resources::ReaderResource;
}
