use std::any::Any;

use gpui::{AnyElement, Context, Window};

pub trait ModalView<H: 'static>: Any {
    fn prepare(&mut self, _window: &mut Window, _cx: &mut Context<H>) {}
    fn render(&self, app: &H, cx: &mut Context<H>) -> AnyElement;
    fn state(&mut self) -> Option<&mut dyn Any> {
        None
    }
}

pub trait ViewHost: Sized + 'static {
    fn open_view(view: Box<dyn ModalView<Self>>, window: Option<&mut Window>);
}

pub fn open<H: ViewHost>(view: impl ModalView<H>, window: Option<&mut Window>) {
    H::open_view(Box::new(view), window);
}
