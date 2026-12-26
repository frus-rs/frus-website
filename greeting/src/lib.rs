//! The New Year card of frus.dev/2027: fireworks over a night sky, and a greeting.
//!
//! A burst is a function of time, so nothing is simulated: the canvas is given the time and
//! draws where each spark is. The show ends by itself, and then the page draws nothing at all.

pub mod sky;

use std::cell::{Cell, RefCell};
use std::time::Duration;

use frus::{
    column, text, Align, AnimationController, BuildContext, Callback, Center, Color, Curve,
    CustomPaint, FontWeight, Listener, ListenerEvent, ListenerEventKind, MediaQuery, Stack,
    TextAlign, Widget,
};

use sky::Burst;

/// How long the show lasts, in seconds.
pub const SHOW: f32 = 40.0;
/// The instant shown, still, to a reader who asked for less motion.
const STILL: f32 = 6.0;

/// What the card says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub greeting: String,
    pub name: String,
}

thread_local! {
    static CARD: RefCell<Card> = RefCell::new(Card::default());
    /// Moves on when the page changes the card.
    static GENERATION: Cell<u64> = const { Cell::new(0) };
}

pub fn set_card(card: Card) {
    CARD.with(|c| *c.borrow_mut() = card);
    GENERATION.with(|g| g.set(g.get() + 1));
}

pub fn root(cx: &BuildContext) -> Box<dyn Widget> {
    // The page's words, looked at a few times a second. No frame is drawn unless they changed.
    let seen = cx.use_state(|| 0u64);
    let poll = seen.clone();
    cx.use_interval(Duration::from_millis(150), move || {
        let now = GENERATION.with(Cell::get);
        if poll.get() != now {
            poll.set(now);
        }
    });
    let card = CARD.with(|c| c.borrow().clone());

    // The show's clock, in seconds.
    let clock = cx.use_animation_controller(|| AnimationController::new(0.0, SHOW));
    let still = MediaQuery::reduce_motion();
    let started = cx.use_ref(|| false);
    if !still && !started.get() {
        started.set(true);
        clock.forward(SHOW, Curve::Linear);
    }
    let now = if still { STILL } else { clock.value() };

    // A press adds a burst where it lands, and starts the show again once it is over.
    let added = cx.use_state(Vec::<Burst>::new);
    let bursts = added.get();
    let size = MediaQuery::of().size;
    let canvas = CustomPaint::new(size.width, size.height, move |scene, area, _theme| {
        sky::paint(scene, area, now, &bursts);
    });
    let pressed = move |event: ListenerEvent| {
        if still || event.kind != ListenerEventKind::Down {
            return None;
        }
        let (added, clock) = (added.clone(), clock.clone());
        Some(Callback::from(move || {
            let over = !clock.is_animating();
            if over {
                clock.set_value(0.0);
                clock.forward(SHOW, Curve::Linear);
            }
            let burst = Burst::pressed(clock.value(), event.local, size);
            added.update(|bursts| {
                bursts.retain(|b| !over && b.alive(burst.start));
                bursts.push(burst);
            });
        }))
    };

    // The words follow the size of the frame, down to a phone's.
    let unit = size.width.min(size.height * 1.6);
    let line = |words: String, size: f32, color: &str| {
        text(words)
            .size(size.round())
            .weight(FontWeight::Bold)
            .color(Color::hex(color))
            .align(TextAlign::Center)
    };
    let mut words = column![
        line(card.greeting, unit * 0.055, "#E8EAEE"),
        line("2027".into(), unit * 0.2, "#FFB020"),
    ]
    .gap(4.0)
    .align(Align::Center);
    if !card.name.is_empty() {
        // A long name takes a smaller size rather than a second line.
        let fit = size.width * 0.9 / (card.name.chars().count() as f32 * 0.72);
        words = words.child(line(card.name, (unit * 0.075).min(fit), "#22D3EE"));
    }

    // The listener is around it all, so that a press on the words counts too.
    let card = Stack::new()
        .width(size.width)
        .height(size.height)
        .layer(canvas)
        .layer(Center::new(words));
    Box::new(Listener::new(card, pressed))
}

#[cfg(target_arch = "wasm32")]
mod web {
    use frus::FrusApp;
    use wasm_bindgen::prelude::*;

    frus::main!(FrusApp::from_fn(crate::root).title("frus 2027"));

    /// The page's words: the greeting in the reader's language, and a name or nothing.
    #[wasm_bindgen]
    pub fn set_card(greeting: String, name: String) {
        crate::set_card(crate::Card { greeting, name });
    }
}
