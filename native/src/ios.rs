//! An iPhone's: a `UIMenu`, as a button's pull-down menu.
//!
//! UIKit has no call that opens a menu at a point. What it has, from iOS
//! 17.4, is a button whose menu is its primary action, and that action
//! performed from code. So the menu is that of an unseen button, a point in
//! size, put in the page's view where the finger is and taken away once the
//! menu has gone. Before 17.4 there is no such call, and unit draws the menu.
//!
//! UIKit is asked from the page's own event and shows the menu after, in its
//! animation: it runs no loop of its own. A choice comes back outside the
//! page's runtime, through the menu's [`Reply`].

use std::cell::RefCell;
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::{Retained, Weak};
use objc2::runtime::ProtocolObject;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSObjectProtocol, NSString};
use objc2_ui_kit::{
    UIAction, UIButton, UIContextMenuConfiguration, UIContextMenuInteraction,
    UIContextMenuInteractionAnimating, UIImage, UIMenu, UIMenuElement, UIMenuElementAttributes,
    UIMenuElementSize, UIMenuElementState, UIMenuOptions, UIUserInterfaceStyle, UIView,
};
use raw_window_handle::RawWindowHandle;
use unit::{Appearance, Entry, Item, Presenter, Reply, SystemMenu};

use crate::translate;

pub(crate) struct Menus {
    view: Retained<UIView>,
    /// The button of the menu last opened, taken away by the next should
    /// UIKit never have said that its menu ended.
    last: RefCell<Weak<Source>>,
}

impl Menus {
    pub(crate) fn over(window: RawWindowHandle) -> Option<Menus> {
        MainThreadMarker::new()?;
        let RawWindowHandle::UiKit(handle) = window else {
            return None;
        };
        // SAFETY: the handle's view is a live `UIView` while the window is
        // borrowed, which it is by the caller, and this is the main thread.
        let view = unsafe { Retained::retain(handle.ui_view.as_ptr().cast::<UIView>()) }?;
        Some(Menus {
            view,
            last: RefCell::new(Weak::default()),
        })
    }
}

impl Presenter for Menus {
    fn menu(&self, menu: &SystemMenu) -> bool {
        let Some(mtm) = MainThreadMarker::new() else {
            return false;
        };
        if !objc2::available!(ios = 17.4) || self.view.window().is_none() {
            return false;
        }
        if let Some(last) = self.last.borrow().load() {
            last.removeFromSuperview();
        }
        let (x, y) = menu.at;
        let source = Source::new(CGRect::new(CGPoint::new(x, y), CGSize::new(1.0, 1.0)), mtm);
        // The page's appearance, where it has one of its own.
        source.setOverrideUserInterfaceStyle(match menu.appearance {
            Appearance::System => UIUserInterfaceStyle::Unspecified,
            Appearance::Light => UIUserInterfaceStyle::Light,
            Appearance::Dark => UIUserInterfaceStyle::Dark,
        });
        source.setMenu(Some(&built(None, &menu.entries, &menu.reply, mtm)));
        source.setShowsMenuAsPrimaryAction(true);
        self.view.addSubview(&source);
        source.performPrimaryAction();
        *self.last.borrow_mut() = Weak::from_retained(&source);
        true
    }
}

/// `entries` as a menu. UIKit has no separator and no heading: a menu shown
/// in line in another is ruled off from its neighbours, under its title, so
/// each run of entries between them is one.
fn built(
    title: Option<&str>,
    entries: &[Entry],
    reply: &Reply,
    mtm: MainThreadMarker,
) -> Retained<UIMenu> {
    let mut groups: Vec<Retained<UIMenuElement>> = Vec::new();
    let mut heading: Option<&str> = None;
    let mut run: Vec<Retained<UIMenuElement>> = Vec::new();
    let close = |heading: &mut Option<&str>,
                 run: &mut Vec<Retained<UIMenuElement>>,
                 groups: &mut Vec<Retained<UIMenuElement>>| {
        let title = heading.take();
        if !run.is_empty() {
            groups.push(group(title, run, None, mtm));
            run.clear();
        }
    };
    for entry in entries {
        match entry {
            Entry::Item(i) => run.push(action(i, reply, mtm)),
            Entry::Separator => close(&mut heading, &mut run, &mut groups),
            Entry::Header(label) => {
                close(&mut heading, &mut run, &mut groups);
                heading = Some(label);
            }
            Entry::Submenu {
                label,
                entries,
                enabled,
            } => run.push(if *enabled {
                Retained::into_super(built(Some(label), entries, reply, mtm))
            } else {
                // A menu cannot be disabled: a row of its name that is.
                action(&Item::new(0, label.clone()).enabled(false), reply, mtm)
            }),
            Entry::Palette(items) => {
                close(&mut heading, &mut run, &mut groups);
                let items: Vec<_> = items.iter().map(|i| action(i, reply, mtm)).collect();
                groups.push(group(None, &items, Some(UIMenuElementSize::Small), mtm));
            }
        }
    }
    close(&mut heading, &mut run, &mut groups);
    UIMenu::menuWithTitle_children(
        &NSString::from_str(title.unwrap_or_default()),
        &NSArray::from_retained_slice(&groups),
        mtm,
    )
}

/// `children` in line in the menu that holds them.
fn group(
    title: Option<&str>,
    children: &[Retained<UIMenuElement>],
    size: Option<UIMenuElementSize>,
    mtm: MainThreadMarker,
) -> Retained<UIMenuElement> {
    let menu = UIMenu::menuWithTitle_image_identifier_options_children(
        &NSString::from_str(title.unwrap_or_default()),
        None,
        None,
        UIMenuOptions::DisplayInline,
        &NSArray::from_retained_slice(children),
        mtm,
    );
    if let Some(size) = size {
        menu.setPreferredElementSize(size);
    }
    Retained::into_super(menu)
}

fn action(i: &Item, reply: &Reply, mtm: MainThreadMarker) -> Retained<UIMenuElement> {
    let image = i
        .icon
        .and_then(translate::symbol)
        .and_then(|name| UIImage::systemImageNamed(&NSString::from_str(name)));
    let (id, reply) = (i.id, reply.clone());
    let chosen = RcBlock::new(move |_: NonNull<UIAction>| reply.choose(id));
    // SAFETY: the handler is a block of the type UIKit calls, which copies
    // it, and is called on the main thread.
    let action = unsafe {
        UIAction::actionWithTitle_image_identifier_handler(
            &NSString::from_str(&i.label),
            image.as_deref(),
            None,
            RcBlock::as_ptr(&chosen),
            mtm,
        )
    };
    let mut attributes = UIMenuElementAttributes::empty();
    if !i.enabled {
        attributes |= UIMenuElementAttributes::Disabled;
    }
    if i.destructive {
        attributes |= UIMenuElementAttributes::Destructive;
    }
    action.setAttributes(attributes);
    action.setState(if i.checked {
        UIMenuElementState::On
    } else {
        UIMenuElementState::Off
    });
    Retained::into_super(action)
}

define_class!(
    /// The unseen button a menu opens from, which goes once its menu has:
    /// with it go the menu, its actions and the last of the reply.
    // SAFETY: `UIButton` may be subclassed, and `Source` has no `Drop` of
    // its own.
    #[unsafe(super(UIButton))]
    #[thread_kind = MainThreadOnly]
    #[name = "UnitMenuSource"]
    struct Source;

    unsafe impl NSObjectProtocol for Source {}

    impl Source {
        #[unsafe(method(contextMenuInteraction:willEndForConfiguration:animator:))]
        fn will_end(
            &self,
            interaction: &UIContextMenuInteraction,
            configuration: &UIContextMenuConfiguration,
            animator: Option<&ProtocolObject<dyn UIContextMenuInteractionAnimating>>,
        ) {
            // SAFETY: `UIControl`'s own, which it asks its subclasses to
            // call, with what it was given.
            unsafe {
                let _: () = msg_send![
                    super(self),
                    contextMenuInteraction: interaction,
                    willEndForConfiguration: configuration,
                    animator: animator,
                ];
            }
            // Once the menu has gone, and not before: UIKit may call the
            // chosen action after it says the menu is ending.
            let this = Weak::from(self);
            let gone = RcBlock::new(move || {
                if let Some(this) = this.load() {
                    this.removeFromSuperview();
                }
            });
            match animator {
                Some(animator) => animator.addCompletion(&gone),
                None => gone.call(()),
            }
        }
    }
);

impl Source {
    fn new(frame: CGRect, mtm: MainThreadMarker) -> Retained<Source> {
        let this = Source::alloc(mtm).set_ivars(());
        // SAFETY: `UIView`'s designated initializer, given a frame.
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }
}
