//! A Mac's: an `NSMenu`, popped up over the page's view.
//!
//! AppKit runs a menu in an event loop of its own until it is dismissed, so
//! it is shown from the main queue, once the event that asked for it is done
//! with and neither the page nor Blitz is borrowed. A choice comes back in
//! that loop, outside the page's runtime, and goes through the menu's
//! [`Reply`].

use dispatch2::{DispatchQueue, MainThreadBound};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSControlStateValueOff, NSControlStateValueOn, NSEventModifierFlags, NSImage, NSMenu,
    NSMenuItem, NSView, NSWorkspace,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSPoint, NSString};
use raw_window_handle::RawWindowHandle;
use unit::{Appearance, Entry, Item, Presenter, Reply, SystemMenu};

use crate::translate;

/// Whether Reduce Motion is on.
pub(crate) fn still() -> Option<bool> {
    Some(NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion())
}

pub(crate) struct Menus {
    view: Retained<NSView>,
}

impl Menus {
    pub(crate) fn over(window: RawWindowHandle) -> Option<Menus> {
        MainThreadMarker::new()?;
        let RawWindowHandle::AppKit(handle) = window else {
            return None;
        };
        // SAFETY: the handle's view is a live `NSView` while the window is
        // borrowed, which it is by the caller, and this is the main thread.
        let view = unsafe { Retained::retain(handle.ns_view.as_ptr().cast::<NSView>()) }?;
        Some(Menus { view })
    }
}

impl Presenter for Menus {
    fn menu(&self, menu: &SystemMenu) -> bool {
        let Some(mtm) = MainThreadMarker::new() else {
            return false;
        };
        if self.view.window().is_none() {
            return false;
        }
        let target = Target::new(menu.reply.clone(), mtm);
        let shown = built(&menu.entries, &target, mtm);
        // The page's appearance, where it has one of its own; the window's
        // where it follows the system.
        // SAFETY: the names are AppKit's constants.
        let name = match menu.appearance {
            Appearance::System => None,
            Appearance::Light => Some(unsafe { NSAppearanceNameAqua }),
            Appearance::Dark => Some(unsafe { NSAppearanceNameDarkAqua }),
        };
        if let Some(name) = name {
            shown.setAppearance(NSAppearance::appearanceNamed(name).as_deref());
        }
        let (x, y) = menu.at;
        // The page counts down from the top, as winit's view does; a view
        // that does not counts up from its foot.
        let y = if self.view.isFlipped() {
            y
        } else {
            self.view.bounds().size.height - y
        };
        let what = MainThreadBound::new((shown, self.view.clone()), mtm);
        DispatchQueue::main().exec_async(move || {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            let (menu, view) = what.get(mtm);
            menu.popUpMenuPositioningItem_atLocation_inView(None, NSPoint::new(x, y), Some(view));
        });
        true
    }
}

/// `entries` as a menu, whose items answer to `target`.
fn built(entries: &[Entry], target: &Target, mtm: MainThreadMarker) -> Retained<NSMenu> {
    let menu = NSMenu::new(mtm);
    // What is enabled is what the page says, not what AppKit finds a
    // responder for.
    menu.setAutoenablesItems(false);
    for entry in entries {
        match entry {
            Entry::Item(i) => menu.addItem(&item(i, target, mtm)),
            Entry::Separator => menu.addItem(&NSMenuItem::separatorItem(mtm)),
            Entry::Header(label) => menu.addItem(&header(label, mtm)),
            Entry::Submenu {
                label,
                entries,
                enabled,
            } => {
                let row = NSMenuItem::new(mtm);
                row.setTitle(&NSString::from_str(label));
                row.setEnabled(*enabled);
                row.setSubmenu(Some(&built(entries, target, mtm)));
                menu.addItem(&row);
            }
            Entry::Palette(items) => {
                for i in items {
                    menu.addItem(&item(i, target, mtm));
                }
            }
        }
    }
    menu
}

/// A heading: the system's own from macOS 14, and before it a row that
/// cannot be chosen.
fn header(label: &str, mtm: MainThreadMarker) -> Retained<NSMenuItem> {
    let title = NSString::from_str(label);
    if objc2::available!(macos = 14.0) {
        return NSMenuItem::sectionHeaderWithTitle(&title, mtm);
    }
    let row = NSMenuItem::new(mtm);
    row.setTitle(&title);
    row.setEnabled(false);
    row
}

fn item(i: &Item, target: &Target, mtm: MainThreadMarker) -> Retained<NSMenuItem> {
    let row = NSMenuItem::new(mtm);
    row.setTitle(&NSString::from_str(&i.label));
    row.setEnabled(i.enabled);
    row.setState(if i.checked {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    });
    row.setTag(i.id as isize);
    let to: &AnyObject = target;
    // SAFETY: `chosen:` is `Target`'s, and takes the item. An item holds its
    // target weakly, so it is also what the item represents, which is held:
    // the target, and the reply in it, live for as long as an item may yet
    // send, and are let go with the menu.
    unsafe {
        row.setAction(Some(sel!(chosen:)));
        row.setTarget(Some(to));
        row.setRepresentedObject(Some(to));
    }
    if let Some((key, mods)) = i.shortcut.as_deref().and_then(translate::shortcut) {
        let mut mask = NSEventModifierFlags::empty();
        for (on, flag) in [
            (mods.command, NSEventModifierFlags::Command),
            (mods.shift, NSEventModifierFlags::Shift),
            (mods.option, NSEventModifierFlags::Option),
            (mods.control, NSEventModifierFlags::Control),
        ] {
            if on {
                mask |= flag;
            }
        }
        row.setKeyEquivalent(&NSString::from_str(key.encode_utf8(&mut [0; 4])));
        row.setKeyEquivalentModifierMask(mask);
    }
    if let Some(name) = i.icon.and_then(translate::symbol) {
        let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(name),
            None,
        );
        row.setImage(image.as_deref());
    }
    row
}

define_class!(
    /// What every item of a menu sends its choice to.
    // SAFETY: `NSObject` asks nothing of a subclass, and `Target` has no
    // `Drop` of its own.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "UnitMenuTarget"]
    #[ivars = Reply]
    struct Target;

    unsafe impl NSObjectProtocol for Target {}

    impl Target {
        #[unsafe(method(chosen:))]
        fn chosen(&self, item: &NSMenuItem) {
            self.ivars().choose(item.tag() as usize);
        }
    }
);

impl Target {
    fn new(reply: Reply, mtm: MainThreadMarker) -> Retained<Target> {
        let this = Target::alloc(mtm).set_ivars(reply);
        // SAFETY: `NSObject`'s `init` takes nothing and returns the object.
        unsafe { msg_send![super(this), init] }
    }
}
