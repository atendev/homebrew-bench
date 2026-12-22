use super::*;

fn draw_then_fail(_state: &mut EncounterState, stream: &mut Stream) -> Result<(), EngineError> {
    stream.roll_die(20);
    Err(EngineError::Invalid("fails after a draw".into()))
}

#[test]
fn on_stream_keeps_the_position_of_a_failed_step() {
    let mut state = recharge_state("6", 7);
    let start = state.rng.clone();
    assert!(on_stream(&mut state, draw_then_fail).is_err());
    assert_ne!(state.rng, start);
}

#[test]
fn on_stream_ok_drops_the_position_of_a_failed_step() {
    let mut state = recharge_state("6", 7);
    let start = state.rng.clone();
    assert!(on_stream_ok(&mut state, draw_then_fail).is_err());
    assert_eq!(state.rng, start);
}

#[test]
fn on_stream_ok_keeps_the_position_of_a_step_that_succeeds() {
    let mut state = recharge_state("6", 7);
    let mut expected = Stream::from_state(state.rng.clone());
    let drawn = expected.roll_die(20);
    let rolled = on_stream_ok(&mut state, |_, stream| Ok(stream.roll_die(20))).unwrap();
    assert_eq!(rolled, drawn);
    assert_eq!(state.rng, expected.state());
}
