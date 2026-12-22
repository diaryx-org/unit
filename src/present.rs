//! Who draws what appears over the page: unit, or the system.
//!
//! unit draws everything itself by default, the same on every platform. A
//! page may ask for the system's instead ([`Presents::System`]): a real
//! `NSMenu`, a real `UIMenu`. unit has no platform code to show one with, so
//! the host gives it a [`Presenter`] ([`Unit::set_presenter`]), as it gives
//! it a sleep; the crate `unit-native` in this repository has one for a Mac
//! and one for an iPhone. Where there is none, or it cannot show what it is
//! asked to, unit draws it: a page may always ask.
//!
//! It is a setting beside the theme and not a theme. A theme says what
//! unit's components look like, and the system's take nothing from it; a
//! page may want its own theme and the system's menus both.
//!
//! What the system is asked for today is a context menu
//! ([`ContextMenu`](crate::ContextMenu), [`Unit::open_context_menu`]).

use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;

use crate::menu::Entry;
use crate::theme::Appearance;
use crate::unit::Unit;

/// Who draws what appears over the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Presents {
    /// unit, in the page's theme.
    #[default]
    Unit,
    /// The system, where the host has given unit a [`Presenter`] that can;
    /// unit where it has not.
    System,
}

/// What shows the system's own menus, for a page that asks for them.
pub trait Presenter {
    /// Show `menu`, and say whether it will be shown: `false` leaves it to
    /// unit, which draws it itself.
    ///
    /// It is called while the renderer hands the page an event, with the
    /// page and the renderer both borrowed. So it returns at once and shows
    /// the menu after: a menu that runs an event loop of its own, as
    /// AppKit's does, would come back into both.
    fn menu(&self, menu: &SystemMenu) -> bool;
}

/// A menu the system is asked to show.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SystemMenu {
    /// What it holds. A system's menu shows less than unit's: what it has no
    /// place for (a dot of colour, on a phone a shortcut) is left out.
    pub entries: Vec<Entry>,
    /// Where it opens, in the window, in CSS pixels.
    pub at: (f64, f64),
    /// The appearance the page is in, for a menu to match: a page may be
    /// dark in a light system.
    pub appearance: Appearance,
    /// Where the choice goes.
    pub reply: Reply,
}

/// Where a system's menu says what was chosen. It may be answered from any
/// thread and outside the page's runtime, as the system calls back: the page
/// takes the answer in a task of its own.
///
/// The first answer is the one taken. A reply dropped with none, every clone
/// of it, says nothing was chosen, so a menu that is dismissed has only to
/// be let go.
#[derive(Clone, Debug)]
pub struct Reply(Arc<Answer>);

#[derive(Debug)]
struct Answer(Arc<Mutex<Slot>>);

#[derive(Debug, Default)]
struct Slot {
    /// `Some(None)` once it is known that nothing was chosen.
    answer: Option<Option<usize>>,
    waker: Option<Waker>,
}

impl Answer {
    fn give(&self, chosen: Option<usize>) {
        let waker = {
            let mut slot = self.0.lock().unwrap_or_else(|e| e.into_inner());
            if slot.answer.is_some() {
                return;
            }
            slot.answer = Some(chosen);
            slot.waker.take()
        };
        // With the lock let go: waking may poll the page at once.
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl Drop for Answer {
    fn drop(&mut self) {
        self.give(None);
    }
}

impl Reply {
    /// The item `id` ([`Item::id`](crate::Item)) was chosen.
    pub fn choose(&self, id: usize) {
        self.0.give(Some(id));
    }

    fn new() -> (Reply, Chosen) {
        let slot = Arc::new(Mutex::new(Slot::default()));
        (Reply(Arc::new(Answer(slot.clone()))), Chosen(slot))
    }
}

/// The answer to a [`Reply`], once there is one.
struct Chosen(Arc<Mutex<Slot>>);

impl Future for Chosen {
    type Output = Option<usize>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<usize>> {
        let mut slot = self.0.lock().unwrap_or_else(|e| e.into_inner());
        match slot.answer {
            Some(answer) => Poll::Ready(answer),
            None => {
                slot.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

impl Unit {
    /// What shows the system's own menus for this page, or `None` for
    /// nothing: until a host sets one, unit draws every menu.
    pub fn set_presenter(&self, presenter: Option<Rc<dyn Presenter>>) {
        self.presenter.clone().set(presenter);
    }

    /// Who draws what appears over the page, for a page that lays out its
    /// own root; [`UnitRoot`](crate::UnitRoot) sets it from its `presents`.
    pub fn set_presents(&self, presents: Presents) {
        self.presents.clone().set(presents);
    }

    /// Open `entries` as a context menu at `at`, in the window: the system's
    /// where `presents`, or without it the page, asks for that and the host
    /// has a [`Presenter`] that shows it, and unit's
    /// ([`Unit::open_menu`]) otherwise. `pick` is given the chosen item's id,
    /// after the menu has closed.
    ///
    /// The system's menu is the system's: while it is up the page has no
    /// menu open ([`Unit::is_open`]) and sees none of its keys.
    pub fn open_context_menu(
        &self,
        entries: Vec<Entry>,
        at: (f64, f64),
        presents: Option<Presents>,
        mut pick: impl FnMut(usize) + 'static,
    ) {
        let presents = presents.unwrap_or(*self.presents.peek());
        let presenter = match presents {
            Presents::System => self.presenter.peek().clone(),
            Presents::Unit => None,
        };
        if let Some(presenter) = presenter {
            let (reply, chosen) = Reply::new();
            let menu = SystemMenu {
                entries: entries.clone(),
                at,
                appearance: *self.appearance.peek(),
                reply,
            };
            if presenter.menu(&menu) {
                // A menu of unit's own still open goes: the system's is
                // over it.
                if self.layer.peek().menu_open() {
                    self.close();
                }
                // The root's task, as a menu of unit's own outlives what
                // opened it.
                dioxus::core::spawn_forever(async move {
                    if let Some(id) = chosen.await {
                        pick(id);
                    }
                });
                return;
            }
        }
        self.open_menu(entries, at, 0.0, pick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poll(chosen: &mut Chosen) -> Poll<Option<usize>> {
        Pin::new(chosen).poll(&mut Context::from_waker(Waker::noop()))
    }

    #[test]
    fn the_first_answer_is_the_one_taken() {
        let (reply, mut chosen) = Reply::new();
        assert_eq!(poll(&mut chosen), Poll::Pending);
        reply.choose(3);
        reply.choose(4);
        drop(reply);
        assert_eq!(poll(&mut chosen), Poll::Ready(Some(3)));
    }

    /// Dismissed: every clone let go, and not one before the last.
    #[test]
    fn a_reply_let_go_chose_nothing() {
        let (reply, mut chosen) = Reply::new();
        let other = reply.clone();
        drop(reply);
        assert_eq!(poll(&mut chosen), Poll::Pending);
        drop(other);
        assert_eq!(poll(&mut chosen), Poll::Ready(None));
    }

    /// An answer from another thread wakes the page's task.
    #[test]
    fn an_answer_wakes_the_page() {
        use std::sync::atomic::{AtomicBool, Ordering};
        struct Woken(AtomicBool);
        impl std::task::Wake for Woken {
            fn wake(self: Arc<Self>) {
                self.0.store(true, Ordering::SeqCst);
            }
        }
        let woken = Arc::new(Woken(AtomicBool::new(false)));
        let (reply, mut chosen) = Reply::new();
        let waker = Waker::from(woken.clone());
        let _ = Pin::new(&mut chosen).poll(&mut Context::from_waker(&waker));
        std::thread::spawn(move || reply.choose(1)).join().unwrap();
        assert!(woken.0.load(Ordering::SeqCst));
        assert_eq!(poll(&mut chosen), Poll::Ready(Some(1)));
    }
}
