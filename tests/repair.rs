use lau_jepa_gravity::*;

fn signal(success: f64) -> GravitySignal {
    let mut s = GravitySignal::from_text("lol haha that was so good");
    s.response_success = success;
    s
}

#[test]
fn failing_rooms_escalate_and_ask_for_help() {
    let mut r = RoomGravity::new("r");
    for _ in 0..8 {
        r.record_interaction(&signal(0.0));
    }
    assert!(r.should_escalate());
    assert!(PhoneAFriend::new("big", "small").should_call(&r));
}

#[test]
fn nan_never_enters_the_gravity() {
    let mut g = Gravity::new();
    g.update(0.5);
    g.update(f64::NAN);
    g.nudge_toward(&Gravity::from_value(f64::NAN), 0.5);
    g.nudge_toward(&Gravity::from_value(1.0), f64::NAN);
    assert!(g.value.is_finite());
    assert!(!Gravity::from_value(f64::NAN).value.is_nan());
    let mut r = RoomGravity::new("r");
    r.record_interaction(&signal(f64::NAN));
    assert!(r.gravity.value.is_finite());
    let p = ModelParams::from_gravity(&Gravity::new());
    assert!(p.merge(&p, f64::NAN).temperature.is_finite());
}

#[test]
fn words_are_matched_as_words() {
    let style = |t| GravitySignal::from_text(t).user_style;
    assert_ne!(
        style("The committee was very punctual this year"),
        UserStyle::Playful
    );
    assert_ne!(
        style("Please prefix the showroom file names today"),
        UserStyle::Precise
    );
    assert_ne!(
        style("Please prefix the showroom file names today"),
        UserStyle::Socratic
    );
    assert_eq!(style(""), UserStyle::Mixed);
}

#[test]
fn decay_updates_the_parameters() {
    let mut r = RoomGravity::new("r");
    r.record_interaction(&signal(1.0));
    r.decay_rate = 1.0;
    r.decay();
    assert_eq!(r.current_params(), ModelParams::from_gravity(&r.gravity));
}

#[test]
fn a_room_is_in_one_cluster() {
    let mut f = GravityField::new();
    f.register_room("r");
    f.rooms.get_mut("r").unwrap().gravity.value = 0.2;
    let n: usize = f
        .field_summary()
        .clusters
        .iter()
        .map(|c| c.rooms.len())
        .sum();
    assert_eq!(n, 1);
}

#[test]
fn nan_target_has_no_closest_room() {
    let mut f = GravityField::new();
    f.register_room("r");
    assert_eq!(f.closest_room(f64::NAN), None);
}

#[test]
fn history_variations_and_depth_are_bounded() {
    let mut r = RoomGravity::new("r");
    for _ in 0..1500 {
        r.record_interaction(&signal(0.5));
    }
    assert_eq!(r.interaction_history.len(), 1000);
    assert_eq!(
        PhoneAFriend::new("a", "b")
            .simulate_responses("p", 5000)
            .len(),
        1000
    );
    let mut z = MandelbrotZoom::new("z");
    z.current_depth = u32::MAX;
    assert!(z.zoom_in().is_empty());
}
