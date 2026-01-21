use crate::Event;
use std::cell::RefCell;
use std::sync::mpsc::Sender;

thread_local! {
    static EVENT_SENDER: RefCell<Option<Sender<Event>>> = RefCell::new(None);
}

pub(crate) fn set_event_sender(sender: Sender<Event>) {
    EVENT_SENDER.with(|s| {
        *s.borrow_mut() = Some(sender);
    });
}

pub(crate) fn send_event(event: Event) {
    EVENT_SENDER.with(|s| {
        if let Some(sender) = s.borrow().as_ref() {
            if sender.send(event).is_err() {
                eprintln!("Warning: Event dropped - receiver disconnected");
            }
        }
    });
}
