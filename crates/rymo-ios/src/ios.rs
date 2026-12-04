//! The iPhone: UIKit, driven from Rust with the crates objc2.
//!
//! Three threads. The main thread runs UIKit: the app delegate makes a
//! window with one view, [`RymoView`], and a display link calls it at each
//! refresh of the screen. The interpreter of Rythme runs the app on its own
//! thread (rymo-engine). A third thread serves the windows of Rythme with
//! [`Iphone`]: it hands each frame to the view and takes what the fingers
//! and the keyboard did. They meet in [`Shared`].

use std::cell::{Cell, RefCell};
use std::sync::{Mutex, MutexGuard, OnceLock};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_core_foundation::{CFData, CFType, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo, CGImageByteOrderInfo,
};
use objc2_foundation::{NSDictionary, NSObject, NSObjectProtocol, NSRunLoop, NSRunLoopCommonModes, NSSet, NSString};
use objc2_quartz_core::{CADisplayLink, CALayer, CATransaction, kCAFilterNearest, kCAGravityResizeAspect};
use objc2_ui_kit::{
    UIApplication, UIApplicationDelegate, UIApplicationLaunchOptionsKey, UIColor, UIEvent, UIKeyInput, UIResponder, UIScreen,
    UITextInputTraits, UITouch, UIView, UIViewController, UIWindow,
};
use rythme::window::{Input, Screen};

use crate::{Fit, Touches, bytes};

/// Starts the app: the interpreter, then UIKit, which never returns.
pub fn main() -> ! {
    let dir = std::env::var_os("HOME")
        .map(|home| std::path::PathBuf::from(home).join("Library").join("Application Support"))
        .unwrap_or_else(std::env::temp_dir)
        .join("app");
    std::thread::Builder::new()
        .name("screens".into())
        .spawn(move || {
            let Some((main, child)) = rymo_engine::start(&dir) else { std::process::exit(1) };
            let code = main.serve_with(child, |_title, _width, _height| Ok(Iphone));
            // The program is over: so is the app.
            std::process::exit(code)
        })
        .expect("the thread of the screens");
    let mtm = MainThreadMarker::new().expect("main runs on the main thread");
    let delegate = NSString::from_class(Delegate::class());
    UIApplication::main(None, Some(&delegate), mtm)
}

/// The last frame of Rythme, and what the user did since.
struct Shared {
    frame: Mutex<Frame>,
    touches: Mutex<Touches>,
}

#[derive(Default)]
struct Frame {
    pixels: Vec<u32>,
    width: usize,
    height: usize,
    /// Not shown yet.
    new: bool,
}

fn shared() -> &'static Shared {
    static SHARED: OnceLock<Shared> = OnceLock::new();
    SHARED.get_or_init(|| Shared { frame: Mutex::new(Frame::default()), touches: Mutex::new(Touches::default()) })
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The screen of the iPhone, as Rythme sees it (on the thread of the screens).
struct Iphone;

impl Screen for Iphone {
    fn frame(&mut self, pixels: &[u32], width: usize, height: usize) -> Input {
        {
            let mut frame = lock(&shared().frame);
            frame.pixels.clear();
            frame.pixels.extend_from_slice(pixels);
            frame.width = width;
            frame.height = height;
            frame.new = true;
        }
        lock(&shared().touches).take()
    }
}

thread_local! {
    /// The window, kept for as long as the app runs (on the main thread).
    static WINDOW: RefCell<Option<Retained<UIWindow>>> = const { RefCell::new(None) };
}

define_class!(
    // SAFETY: UIResponder has no subclassing requirements; Delegate has no Drop.
    #[unsafe(super(UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "RymoAppDelegate"]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl UIApplicationDelegate for Delegate {
        #[unsafe(method(application:didFinishLaunchingWithOptions:))]
        fn did_finish_launching(
            &self,
            _application: &UIApplication,
            _options: Option<&NSDictionary<UIApplicationLaunchOptionsKey, AnyObject>>,
        ) -> bool {
            launch(self.mtm());
            true
        }
    }
);

/// The window, its view, and the display link that shows the frames.
#[allow(deprecated)] // UIScreen::mainScreen: the app has one window, on the screen of the phone.
fn launch(mtm: MainThreadMarker) {
    let bounds = UIScreen::mainScreen(mtm).bounds();
    let window = UIWindow::initWithFrame(mtm.alloc(), bounds);
    let view = RymoView::new(mtm, bounds);
    let controller = UIViewController::new(mtm);
    controller.setView(Some(&view));
    window.setRootViewController(Some(&controller));
    window.makeKeyAndVisible();
    // SAFETY: the view answers `step:`, and the display link keeps it alive.
    let link = unsafe { CADisplayLink::displayLinkWithTarget_selector(&view, sel!(step:)) };
    // SAFETY: the main run loop, in its common modes, as UIKit's own animations.
    unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
    WINDOW.with(|w| *w.borrow_mut() = Some(window));
}

struct ViewIvars {
    /// The layer whose picture is the frame of Rythme.
    picture: Retained<CALayer>,
    /// The part of the view no notch hides: (left, top, width, height) in points.
    area: Cell<(f64, f64, f64, f64)>,
    keyboard: Cell<bool>,
    /// The color of the bands around the picture.
    background: Cell<Option<u32>>,
}

define_class!(
    // SAFETY: UIView has no subclassing requirements; RymoView has no Drop.
    #[unsafe(super(UIView, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "RymoView"]
    #[ivars = ViewIvars]
    struct RymoView;

    impl RymoView {
        /// At each refresh of the screen: the last frame, if it is new.
        #[unsafe(method(step:))]
        fn step(&self, _link: &CADisplayLink) {
            self.show();
        }

        #[unsafe(method(canBecomeFirstResponder))]
        fn can_become_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(touchesBegan:withEvent:))]
        fn touches_began(&self, touches: &NSSet<UITouch>, event: Option<&UIEvent>) {
            let fingers = event.and_then(|e| e.allTouches()).map(|t| t.count()).unwrap_or(1);
            if fingers >= 2 {
                lock(&shared().touches).cancel();
                self.toggle_keyboard();
            } else if let Some(at) = self.where_(touches) {
                lock(&shared().touches).finger_down(at);
            }
        }

        #[unsafe(method(touchesMoved:withEvent:))]
        fn touches_moved(&self, touches: &NSSet<UITouch>, _event: Option<&UIEvent>) {
            if let Some(at) = self.where_(touches) {
                lock(&shared().touches).finger_moved(at);
            }
        }

        #[unsafe(method(touchesEnded:withEvent:))]
        fn touches_ended(&self, touches: &NSSet<UITouch>, _event: Option<&UIEvent>) {
            if let Some(at) = self.where_(touches) {
                lock(&shared().touches).finger_up(at);
            }
        }

        #[unsafe(method(touchesCancelled:withEvent:))]
        fn touches_cancelled(&self, _touches: &NSSet<UITouch>, _event: Option<&UIEvent>) {
            lock(&shared().touches).cancel();
        }
    }

    unsafe impl NSObjectProtocol for RymoView {}

    unsafe impl UITextInputTraits for RymoView {}

    unsafe impl UIKeyInput for RymoView {
        #[unsafe(method(hasText))]
        fn has_text(&self) -> bool {
            true
        }

        #[unsafe(method(insertText:))]
        fn insert_text(&self, text: &NSString) {
            lock(&shared().touches).type_text(&text.to_string());
        }

        #[unsafe(method(deleteBackward))]
        fn delete_backward(&self) {
            lock(&shared().touches).backspace();
        }
    }
);

impl RymoView {
    fn new(mtm: MainThreadMarker, frame: CGRect) -> Retained<Self> {
        let picture = CALayer::new();
        // SAFETY: constants of QuartzCore.
        unsafe {
            picture.setContentsGravity(kCAGravityResizeAspect);
            picture.setMagnificationFilter(kCAFilterNearest);
        }
        let this = Self::alloc(mtm).set_ivars(ViewIvars {
            picture: picture.clone(),
            area: Cell::new((0.0, 0.0, frame.size.width, frame.size.height)),
            keyboard: Cell::new(false),
            background: Cell::new(None),
        });
        // SAFETY: UIView's designated initializer.
        let this: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        this.layer().addSublayer(&picture);
        this.setMultipleTouchEnabled(true);
        this.setBackgroundColor(Some(&UIColor::blackColor()));
        this
    }

    /// Where a finger is, in pixels of the frame.
    fn where_(&self, touches: &NSSet<UITouch>) -> Option<(f64, f64)> {
        let touch = touches.anyObject()?;
        let point = touch.locationInView(Some(self));
        let (width, height) = {
            let frame = lock(&shared().frame);
            (frame.width, frame.height)
        };
        Some(Fit::within(width as f64, height as f64, self.ivars().area.get()).to_frame(point.x, point.y))
    }

    fn toggle_keyboard(&self) {
        let open = !self.ivars().keyboard.get();
        self.ivars().keyboard.set(open);
        if open {
            self.becomeFirstResponder();
        } else {
            self.resignFirstResponder();
        }
    }

    /// Puts the last frame on the screen, in the part no notch hides.
    fn show(&self) {
        let bounds = self.bounds();
        let insets = self.safeAreaInsets();
        let area = (
            insets.left,
            insets.top,
            (bounds.size.width - insets.left - insets.right).max(0.0),
            (bounds.size.height - insets.top - insets.bottom).max(0.0),
        );
        let moved = area != self.ivars().area.get();
        self.ivars().area.set(area);
        let (image, corner) = {
            let mut frame = lock(&shared().frame);
            if !frame.new && !moved {
                return;
            }
            frame.new = false;
            (image(&frame.pixels, frame.width, frame.height), frame.pixels.first().copied())
        };
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        let picture = &self.ivars().picture;
        picture.setFrame(CGRect::new(CGPoint::new(area.0, area.1), CGSize::new(area.2, area.3)));
        if let Some(image) = &image {
            let object: &CFType = image;
            // SAFETY: a layer's contents may be a CGImage.
            unsafe { picture.setContents(Some(AsRef::<AnyObject>::as_ref(object))) };
        }
        CATransaction::commit();
        // The bands around the picture: the color of its corner, its background most of the time.
        if let Some(color) = corner.filter(|c| Some(*c) != self.ivars().background.get()) {
            self.ivars().background.set(Some(color));
            let part = |shift: u32| ((color >> shift) & 0xff) as f64 / 255.0;
            self.setBackgroundColor(Some(&UIColor::colorWithRed_green_blue_alpha(part(16), part(8), part(0), 1.0)));
        }
    }
}

/// A frame of Rythme as a CGImage.
fn image(pixels: &[u32], width: usize, height: usize) -> Option<objc2_core_foundation::CFRetained<CGImage>> {
    if width == 0 || height == 0 || pixels.len() < width * height {
        return None;
    }
    let data = CFData::from_bytes(&bytes(&pixels[..width * height]));
    let provider = CGDataProvider::with_cf_data(Some(&data))?;
    let space = CGColorSpace::new_device_rgb()?;
    let info = CGBitmapInfo(CGImageByteOrderInfo::Order32Little.0 | CGImageAlphaInfo::NoneSkipFirst.0);
    // SAFETY: `width × height` pixels of 4 bytes, rows of `4 × width` bytes; no decode array.
    unsafe {
        CGImage::new(
            width,
            height,
            8,
            32,
            width * 4,
            Some(&space),
            info,
            Some(&provider),
            std::ptr::null(),
            false,
            CGColorRenderingIntent::RenderingIntentDefault,
        )
    }
}
