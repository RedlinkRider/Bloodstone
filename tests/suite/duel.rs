//! The sample duel, whole and led by a host round by round. The numbers are
//! those of UZDoom 5.0.4.

use bloodstone::{Arguments, Limits, Natives, Object, Program, Returned, Session};

use crate::interface::load;

fn program() -> Program {
    load(&[("duel.zs", include_str!("../../samples/duel.zs"))]).unwrap()
}

/// Calls a function that cannot fail, such as `Duel.Start`.
fn call<A: Arguments, R: Returned>(
    program: &Program,
    session: &mut Session<()>,
    name: &str,
    values: A,
) -> R {
    let (class, name) = name.split_once('.').unwrap();
    let function = program.function::<A, R>(class, name).unwrap();
    session.call(&function, values, &mut ()).unwrap()
}

#[test]
fn a_whole_duel_ends_as_in_uzdoom() {
    let program = program();
    let mut session = Session::start(&program, &Natives::new(), Limits::default()).unwrap();

    let result: i32 = call(&program, &mut session, "Duel.Whole", ());

    assert_eq!(result, 6005);
}

#[test]
fn a_host_keeps_a_duel_from_one_round_to_the_next() {
    let program = program();
    let mut session = Session::start(&program, &Natives::new(), Limits::default()).unwrap();

    for (imp_health, rounds, outcome) in [(200, 6, 145), (33, 3, -30)] {
        let healths = (imp_health, 50);
        let duel: Option<Object> = call(&program, &mut session, "Duel.Start", healths);
        session.keep(duel).unwrap();

        let mut fought = 0;
        loop {
            fought += 1;
            let goes_on: bool = call(&program, &mut session, "Duel.Fight", (duel,));
            session.collect(&mut ()).unwrap();
            let left: i32 = call(&program, &mut session, "Duel.Outcome", (duel,));
            assert_eq!(goes_on, left == 0);
            if !goes_on {
                assert_eq!((fought, left), (rounds, outcome));
                break;
            }
        }
        session.release(duel).unwrap();
    }
}
