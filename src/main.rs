use std::time::Duration;

slint::slint! {
    // Needle component
    // Container height = 2 * needle-length, centered at clock center
    // Rotation happens around container center (= clock center)
    component Needle inherits Rectangle {
        in property <length> needle-width: 8px;
        in property <length> needle-length: 150px;
        in property <angle> needle-rotation: 0deg;
        in property <color> needle-color: white;
        in property <length> center-x: 0px;
        in property <length> center-y: 0px;
        in property <float> needle-scale: 1.0;

        // Container sized and positioned so its center is at clock center
        width: needle-width;
        height: needle-length * 2;
        x: center-x - needle-width / 2;
        y: center-y - needle-length;
        background: transparent;

        // Rotating element - fills parent, rotates around its center
        Rectangle {
            width: 100%;
            height: 100%;
            background: transparent;
            transform-rotation: needle-rotation;

            // Visible needle - scaled from center
            Rectangle {
                property <length> scaled-height: parent.height / 2 * needle-scale;
                x: 0;
                y: parent.height / 2 - scaled-height;
                width: 100%;
                height: scaled-height;
                background: needle-color;
                border-radius: needle-width / 2;
            }
        }
    }

    // Minute marker dot
    component MinuteMarker inherits Text {
        in property <length> radius;
        in property <int> position;
        in property <length> font-sz: 12px;
        in property <length> center-x: 0px;
        in property <length> center-y: 0px;

        property <angle> ang: position * 6deg - 90deg;

        text: "・";
        color: #888888;
        font-size: font-sz;
        x: center-x + radius * cos(ang) - self.width / 2;
        y: center-y + radius * sin(ang) - self.height / 2;
    }

    // Number positioned on a circle
    component ClockNumber inherits Text {
        in property <string> label;
        in property <length> radius;
        in property <float> position;
        in property <int> total: 12;
        in property <length> font-sz: 48px;
        in property <length> center-x: 0px;
        in property <length> center-y: 0px;

        // Calculate angle: 0 = top (12 o'clock), clockwise
        property <angle> ang: position * 360deg / total - 90deg;

        text: label;
        color: white;
        font-size: font-sz;
        x: center-x + radius * cos(ang) - self.width / 2;
        y: center-y + radius * sin(ang) - self.height / 2;
    }

    export component Clock inherits Window {
        width: 480px;
        height: 480px;

        in property <int> hours: 0;
        in property <int> minutes: 0;
        in property <int> seconds: 0;

        property <bool> detailed: false;
        property <length> size: min(root.width, root.height);
        property <length> cx: root.width / 2;
        property <length> cy: root.height / 2;
        property <length> r: size / 2;  // = circle.r in Qt

        // Mode-dependent properties (default: simple mode)
        property <length> hour-r: r * 0.80;
        property <length> hour-font: r * 0.25;
        property <length> minute-r: r * 1.25;
        property <float> minute-opacity: 0.0;
        property <length> hour-needle-len: r * 0.55;
        property <length> minute-needle-len: r * 0.75;
        property <float> second-opacity: 0.0;
        property <length> sep-radius: size * 0.52;
        property <length> minute-marker-r: minute-r * 0.98;

        background: black;

        states [
            detailed when detailed : {
                hour-r: r * 0.60;
                hour-font: r * 0.20;
                minute-r: r * 0.88;
                minute-opacity: 0.75;
                hour-needle-len: r * 0.43;
                minute-needle-len: r * 0.80;
                second-opacity: 1.0;
                sep-radius: size * 0.38;

                in-out {
                    animate hour-r, hour-font, minute-r, minute-opacity, hour-needle-len, minute-needle-len, second-opacity, sep-radius {
                        duration: 500ms;
                        easing: ease-out-expo;
                    }
                }
            }
        ]

        // Background circle
        Rectangle {
            width: size;
            height: size;
            x: (root.width - self.width) / 2;
            y: (root.height - self.height) / 2;
            border-radius: size / 2;
            background: black;
        }

        // Minute markers (dots between numbers) - 60 positions, skip multiples of 5
        for i in 60 : MinuteMarker {
            radius: minute-marker-r;
            position: i;
            font-sz: r * 0.045;
            opacity: minute-opacity;
            center-x: cx;
            center-y: cy;
            visible: mod(i, 5) != 0;
        }

        // Minute numbers (outer ring, only in detailed mode)
        // Special "60" display: "6" in gray, "0" in white
        Text {
            property <angle> ang: -90deg;
            text: "6";
            color: #888888;
            font-size: r * 0.075;
            x: cx + minute-r * cos(ang) - self.width - zero-label.width / 2;
            y: cy + minute-r * sin(ang) - self.height / 2;
            opacity: minute-opacity;
        }
        zero-label := Text {
            property <angle> ang: -90deg;
            text: "0";
            color: white;
            font-size: r * 0.10;
            x: cx + minute-r * cos(ang) - self.width / 2;
            y: cy + minute-r * sin(ang) - self.height / 2;
            opacity: minute-opacity;
        }
        for data in [
            { label: "５", pos: 1 }, { label: "10", pos: 2 }, { label: "15", pos: 3 },
            { label: "20", pos: 4 }, { label: "25", pos: 5 }, { label: "30", pos: 6 },
            { label: "35", pos: 7 }, { label: "40", pos: 8 }, { label: "45", pos: 9 },
            { label: "50", pos: 10 }, { label: "55", pos: 11 },
        ] : ClockNumber {
            label: data.label;
            radius: minute-r;
            position: data.pos;
            total: 12;
            font-sz: r * 0.10;
            opacity: minute-opacity;
            center-x: cx;
            center-y: cy;
        }

        // Separator circle (gray, matching Qt's minutes.color)
        Rectangle {
            width: sep-radius * 2;
            height: sep-radius * 2;
            x: cx - sep-radius;
            y: cy - sep-radius;
            border-radius: sep-radius;
            border-width: 5px;
            border-color: #888888;
            opacity: minute-opacity;
            background: transparent;
        }

        // Hour numbers (Japanese numerals for 1-9, regular for 10-12)
        for data in [
            { label: "12", pos: 0 }, { label: "１", pos: 1 }, { label: "２", pos: 2 },
            { label: "３", pos: 3 }, { label: "４", pos: 4 }, { label: "５", pos: 5 },
            { label: "６", pos: 6 }, { label: "７", pos: 7 }, { label: "８", pos: 8 },
            { label: "９", pos: 9 }, { label: "10", pos: 10 }, { label: "11", pos: 11 },
        ] : ClockNumber {
            label: data.label;
            radius: hour-r;
            position: data.pos;
            font-sz: hour-font;
            center-x: cx;
            center-y: cy;
        }

        // Hour needle
        Needle {
            needle-width: r * 0.04;
            needle-length: hour-needle-len;
            needle-rotation: hours * 30deg + minutes * 0.5deg;
            needle-color: white;
            center-x: cx;
            center-y: cy;
        }

        // Minute needle (gray, matching Qt's minutes.color)
        Needle {
            needle-width: r * 0.03;
            needle-length: minute-needle-len;
            needle-rotation: minutes * 6deg;
            needle-color: #cccccc;
            center-x: cx;
            center-y: cy;
        }

        // Second needle (light red, matching Qt's Qt.lighter('red'))
        // Scale from center like Qt's scale: opacity
        Needle {
            needle-width: r * 0.02;
            needle-length: minute-needle-len;
            needle-scale: second-opacity;
            needle-rotation: seconds * 6deg;
            needle-color: #ff8080;
            opacity: second-opacity;
            center-x: cx;
            center-y: cy;
        }

        // Center dot
        Rectangle {
            property <length> dot-size: r * 0.08;
            width: dot-size;
            height: dot-size;
            x: cx - dot-size / 2;
            y: cy - dot-size / 2;
            border-radius: dot-size / 2;
            background: white;
        }

        // Touch area for mode toggle
        TouchArea {
            clicked => {
                detailed = !detailed;
            }
        }
    }
}

fn get_current_time() -> (i32, i32, i32) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    // JST (UTC+9)
    let jst_offset = 9 * 3600;
    let local_secs = (now + jst_offset) % 86400;

    let hours = (local_secs / 3600) % 12;
    let minutes = (local_secs % 3600) / 60;
    let seconds = local_secs % 60;

    (hours as i32, minutes as i32, seconds as i32)
}

fn ms_until_next_second() -> u64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let ms = now.subsec_millis() as u64;
    (1000 - ms).max(1)
}

fn main() {
    use std::rc::Rc;
    use std::cell::RefCell;

    let app = Clock::new().unwrap();

    // Track last displayed second
    let last_second: Rc<RefCell<i32>> = Rc::new(RefCell::new(-1));

    // Single timer
    let timer = Rc::new(slint::Timer::default());

    // Shared callback
    type Callback = Rc<RefCell<Option<Box<dyn FnMut()>>>>;
    let callback: Callback = Rc::new(RefCell::new(None));

    // Initial update
    let (h, m, s) = get_current_time();
    app.set_hours(h);
    app.set_minutes(m);
    app.set_seconds(s);
    *last_second.borrow_mut() = s;

    // Setup the callback
    let weak = app.as_weak();
    let last_sec = last_second.clone();
    let timer_ref = timer.clone();
    let callback_ref = callback.clone();

    *callback.borrow_mut() = Some(Box::new(move || {
        let (h, m, s) = get_current_time();
        let prev = *last_sec.borrow();

        if s != prev {
            // Second changed - update display
            if let Some(app) = weak.upgrade() {
                app.set_hours(h);
                app.set_minutes(m);
                app.set_seconds(s);
            }
            *last_sec.borrow_mut() = s;
        }

        // Always use 90% of remaining time (asymptotically approaches boundary)
        let ms = ms_until_next_second();
        let delay = (ms * 9 / 10).max(10);

        // Schedule next check
        let cb = callback_ref.clone();
        timer_ref.start(
            slint::TimerMode::SingleShot,
            Duration::from_millis(delay),
            move || {
                if let Some(ref mut f) = *cb.borrow_mut() {
                    f();
                }
            },
        );
    }));

    // Start initial timer
    let cb = callback.clone();
    let initial_delay = (ms_until_next_second() * 9 / 10).max(10);
    timer.start(
        slint::TimerMode::SingleShot,
        Duration::from_millis(initial_delay),
        move || {
            if let Some(ref mut f) = *cb.borrow_mut() {
                f();
            }
        },
    );

    app.run().unwrap();
}
