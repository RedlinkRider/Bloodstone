//! Which objects are gone after `Session::collect`, and when.

use std::collections::{BTreeMap, BTreeSet};

use bloodstone::{
    Arguments, Call, CallError, CallErrorKind, Limits, Natives, Object, Program, Returned, Session,
};

use crate::interface::load;

const NODES: &str = "\
class Node
{
	Node Next, Other;
	int Id;
	native static void Died(int id);
	native static void Remember(Node it);
	override void OnDestroy() { Died(Id); }
	static Node Make(int id, Node next) { Node it = new(); it.Id = id; it.Next = next; return it; }
	static void Link(Node it, Node next) { it.Next = next; }
	static void LinkOther(Node it, Node other) { it.Other = other; }
	static Node Following(Node it) { return it.Next; }
	static int Number(Node it) { return it ? it.Id : -1; }
	static void End(Node it) { it.Destroy(); }
	static void MakeRow(int count) { Node it; for (int i = 0; i < count; i++) it = Make(i, it); Remember(it); }
	static void Waste(int count) { while (count-- > 0) new(\"Waste\"); }
}
class Waste {}
class Child : Node { Node Own; }
class Faulty : Node { override void OnDestroy() { Died(Id); Id = Next.Id; } }
class Endless : Node { override void OnDestroy() { Died(Id); while (true); } }
class Clinging : Node
{
	// Everything is still there, but nobody can save it.
	override void OnDestroy() { Died(Next.Id * 10); Other.Next = self; Other.Other = Next; Make(Id + 1, null); }
}
class Maker
{
	static Node Faulty(int id) { Node it = new(\"Faulty\"); it.Id = id; return it; }
	static Node Endless(int id) { Node it = new(\"Endless\"); it.Id = id; return it; }
	static Node Child(int id) { Node it = new(\"Child\"); it.Id = id; return it; }
	static void EndWaste(int count) { while (count-- > 0) { let it = new(\"Waste\"); it.Destroy(); } }
	static Node Clinging(int id) { Node it = new(\"Clinging\"); it.Id = id; return it; }
}
struct Pair { int number; Node left, right; }
struct Pairs { Pair first; int number; Pair second; }
class Holder : Node
{
	int before; Pairs pairs; int after; Node last;
	static Node Hold(Node a, Node b, Node c, Node d, Node last)
	{
		Holder it = new(); it.last = last;
		it.pairs.first.left = a; it.pairs.first.right = b;
		it.pairs.second.left = c; it.pairs.second.right = d;
		return it;
	}
}
";

#[derive(Default)]
struct Game {
    died: Vec<i32>,
    remembered: Option<Object>,
}

struct Running {
    program: Program,
    session: Session<Game>,
    game: Game,
}

impl Running {
    fn new(limits: Limits) -> Self {
        let program = load(&[("node.zs", NODES)]).unwrap();
        let mut natives = Natives::new();
        natives
            .add("Node", "Died", |call: &mut Call<Game>, id: i32| {
                call.host().died.push(id);
                Ok(())
            })
            .add(
                "Node",
                "Remember",
                |call: &mut Call<Game>, it: Option<Object>| {
                    call.keep(it)?;
                    let before = std::mem::replace(&mut call.host().remembered, it);
                    call.release(before)
                },
            );
        Self {
            session: Session::start(&program, &natives, limits).unwrap(),
            program,
            game: Game::default(),
        }
    }

    fn try_call<A: Arguments, R: Returned>(
        &mut self,
        name: &str,
        values: A,
    ) -> Result<R, CallError> {
        let (class, name) = name.split_once('.').unwrap();
        let function = self.program.function::<A, R>(class, name).unwrap();
        self.session.call(&function, values, &mut self.game)
    }

    fn call<A: Arguments, R: Returned>(&mut self, name: &str, values: A) -> R {
        self.try_call(name, values).unwrap()
    }

    fn make(&mut self, id: i32, next: Option<Object>) -> Option<Object> {
        self.call("Node.Make", (id, next))
    }

    fn number(&mut self, it: Option<Object>) -> i32 {
        self.call("Node.Number", (it,))
    }

    /// Makes so many objects that it is worth to collect, and does it.
    fn try_collect(&mut self) -> Result<Vec<i32>, CallError> {
        self.call::<_, ()>("Node.Waste", (5_000,));
        self.session.collect(&mut self.game)?;
        Ok(std::mem::take(&mut self.game.died))
    }

    /// The same. Gives the nodes that died.
    fn collect(&mut self) -> Vec<i32> {
        self.try_collect().unwrap()
    }
}

#[test]
fn what_nothing_needs_dies_and_the_oldest_comes_first() {
    let mut running = Running::new(Limits::default());
    let last = running.make(1, None);
    let first = running.make(2, last);
    running.session.keep(first).unwrap();
    // A circle, which nothing else refers to.
    let one = running.make(3, None);
    let two = running.make(4, one);
    running.call::<_, ()>("Node.Link", (one, two));
    running.make(5, last);

    assert_eq!(running.collect(), [3, 4, 5]);
    assert_eq!(running.collect(), []);
    assert_eq!((running.number(first), running.number(last)), (2, 1));

    // Later objects use the places of earlier ones, and still die in order.
    let ids: Vec<_> = (10..60).collect();
    for id in &ids {
        running.make(*id, None);
    }
    assert_eq!(running.collect(), ids);

    running.session.release(first).unwrap();
    assert_eq!(running.collect(), [1, 2]);
}

/// Never as another one that got its place.
#[test]
fn a_struct_in_an_object_keeps_what_it_holds() {
    let mut running = Running::new(Limits::default());
    let all: Vec<_> = (1..=5).map(|it| running.make(it, None)).collect();
    let values = (all[0], all[1], all[2], all[3], all[4]);
    let holder: Option<Object> = running.call("Holder.Hold", values);
    running.make(6, None);
    running.session.keep(holder).unwrap();

    assert_eq!(running.collect(), [6]);
    running.session.release(holder).unwrap();
    assert_eq!(running.collect(), [1, 2, 3, 4, 5, 0]);
}

#[test]
fn an_object_that_is_gone_counts_as_null() {
    let mut running = Running::new(Limits::default());
    let nodes: Vec<_> = (0..100).map(|id| running.make(id, None)).collect();
    assert_eq!(running.collect().len(), 100);
    running.collect();

    let new: Vec<_> = (100..10_000).map(|id| running.make(id, None)).collect();
    for node in nodes {
        assert_eq!(running.number(node), -1);
        assert!(!new.contains(&node));
        // Neither does it keep the other one.
        running.session.keep(node).unwrap();
        running.session.release(node).unwrap();
    }
    assert_eq!(running.collect().len(), 9_900);
}

#[test]
fn nothing_happens_while_little_is_new() {
    let mut running = Running::new(Limits::default());
    running.make(1, None);
    running.session.collect(&mut running.game).unwrap();
    assert!(running.game.died.is_empty());

    // Not even a script could notice, so a small limit has to count too.
    let mut small = Running::new(Limits::default().with_memory(8 * 1024));
    for id in 0..10_000 {
        small.make(id, None);
        small.session.collect(&mut small.game).unwrap();
    }
    assert!(small.game.died.len() > 9_900);
}

#[test]
fn an_object_is_kept_until_it_is_released_as_often() {
    let mut running = Running::new(Limits::default());
    let node = running.make(7, None);
    running.session.keep(None).unwrap();
    running.session.release(node).unwrap();
    running.session.keep(node).unwrap();
    running.session.keep(node).unwrap();
    running.session.release(node).unwrap();
    assert_eq!(running.collect(), []);
    running.session.release(node).unwrap();
    assert_eq!(running.collect(), [7]);

    let mut other = Running::new(Limits::default());
    let node = other.make(8, None);
    let error = running.session.keep(node).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::OtherSession);
    let error = running.session.release(node).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::OtherSession);
}

/// The host still reaches it, but no field does.
#[test]
fn a_destroyed_object_can_be_kept() {
    let mut running = Running::new(Limits::default());
    let inner = running.make(1, None);
    let node = running.make(2, inner);
    let holder = running.make(3, node);
    running.session.keep(node).unwrap();
    running.session.keep(holder).unwrap();
    running.call::<_, ()>("Node.End", (node,));
    assert_eq!(running.collect(), [2]);

    assert_eq!(running.number(node), 2);
    let next = running.call("Node.Following", (node,));
    assert_eq!(running.number(next), 1);
    assert_eq!(
        running.call::<_, Option<Object>>("Node.Following", (holder,)),
        None
    );
    running.session.release(node).unwrap();
    assert_eq!(running.collect(), [1]);
    assert_eq!(running.number(node), -1);
}

#[test]
fn a_failed_ondestroy_is_reported_and_the_rest_goes_on() {
    let mut running = Running::new(Limits::default().with_instructions(1_000_000));
    running.make(1, None);
    let _faulty: Option<Object> = running.call("Maker.Faulty", (2,));
    running.make(3, None);
    let _endless: Option<Object> = running.call("Maker.Endless", (4,));
    running.make(5, None);

    let error = running.try_collect().unwrap_err();
    assert_eq!(
        error.to_string(),
        "node.zs:19: a script uses an object or argument that is `null`, in Faulty.OnDestroy"
    );
    assert_eq!(error.trace().len(), 1);
    assert_eq!(running.game.died, [1, 2]);
    // Even though little is new now.
    let error = running.session.collect(&mut running.game).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::TooManyInstructions);
    assert_eq!(running.game.died, [1, 2, 3, 4]);
    running.session.collect(&mut running.game).unwrap();
    assert_eq!(running.game.died, [1, 2, 3, 4, 5]);
}

/// Even if too little is left for another round.
#[test]
fn the_rest_of_a_failed_round_is_not_forgotten() {
    let mut running = Running::new(Limits::default());
    let _faulty: Option<Object> = running.call("Maker.Faulty", (1,));
    running.make(2, None);
    running.call::<_, ()>("Maker.EndWaste", (5_000,));

    running.session.collect(&mut running.game).unwrap_err();
    assert_eq!(running.game.died, [1]);
    running.session.collect(&mut running.game).unwrap();
    assert_eq!(running.game.died, [1, 2]);
}

/// Seen in UZDoom 5.0.4: dying objects still reach each other, and those that
/// they create die later.
#[test]
fn ondestroy_cannot_save_an_object() {
    let mut running = Running::new(Limits::default());
    let holder = running.make(1, None);
    running.session.keep(holder).unwrap();
    let clinging: Option<Object> = running.call("Maker.Clinging", (20,));
    let friend = running.make(3, None);
    running.call::<_, ()>("Node.Link", (clinging, friend));
    running.call::<_, ()>("Node.LinkOther", (clinging, holder));

    assert_eq!(running.collect(), [30, 3]);
    let next: Option<Object> = running.call("Node.Following", (holder,));
    assert_eq!(next, None);
    assert_eq!(running.collect(), [21]);
    assert_eq!((running.number(clinging), running.number(holder)), (-1, 1));
}

/// Neither the row nor the many objects use up the stack or the memory.
#[test]
fn a_very_long_row_of_objects() {
    let mut running = Running::new(Limits::default());
    for _ in 0..3 {
        running.call::<_, ()>("Node.MakeRow", (300_000,));
        // Once more to free what died, or the next row would not fit.
        for _ in 0..2 {
            running.session.collect(&mut running.game).unwrap();
        }
    }
    let remembered = running.game.remembered;
    assert_eq!(running.number(remembered), 299_999);
    // The other two rows.
    assert_eq!(running.game.died.len(), 600_000);
}

/// Compares many random changes with a simple model of who refers to whom.
#[test]
fn random_changes_leave_what_a_model_expects() {
    let mut running = Running::new(Limits::default());
    let mut random = 12_345_u64;
    let mut below = |end: usize| {
        random = random
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        usize::try_from(random >> 33).unwrap() % end
    };
    let mut objects: BTreeMap<i32, Option<Object>> = BTreeMap::new();
    let mut fields: BTreeMap<(i32, bool), i32> = BTreeMap::new();
    let mut kept: Vec<i32> = Vec::new();
    let mut destroyed: BTreeSet<i32> = BTreeSet::new();
    let mut next_id = 0;
    for _ in 0..60 {
        for _ in 0..40 {
            let ids: Vec<_> = objects.keys().copied().collect();
            match below(9) {
                0..3 => {
                    let object = if below(2) == 0 {
                        running.make(next_id, None)
                    } else {
                        running.call("Maker.Child", (next_id,))
                    };
                    objects.insert(next_id, object);
                    next_id += 1;
                }
                _ if ids.is_empty() => {}
                3..6 => {
                    let (from, to) = (ids[below(ids.len())], ids[below(ids.len())]);
                    let is_other = below(2) == 1;
                    let name = ["Node.Link", "Node.LinkOther"][usize::from(is_other)];
                    running.call::<_, ()>(name, (objects[&from], objects[&to]));
                    fields.insert((from, is_other), to);
                }
                6 => {
                    let id = ids[below(ids.len())];
                    running.session.keep(objects[&id]).unwrap();
                    kept.push(id);
                }
                7 => {
                    let id = ids[below(ids.len())];
                    running.call::<_, ()>("Node.End", (objects[&id],));
                    destroyed.insert(id);
                }
                _ if kept.is_empty() => {}
                _ => {
                    let id = kept.swap_remove(below(kept.len()));
                    running.session.release(objects[&id]).unwrap();
                }
            }
        }
        // Forgets the calls of `OnDestroy` from before.
        running.game.died.clear();
        fields.retain(|_, to| !destroyed.contains(to));
        let (mut needed, mut waiting) = (BTreeSet::new(), kept.clone());
        while let Some(id) = waiting.pop() {
            if needed.insert(id) {
                let targets = [false, true].map(|it| fields.get(&(id, it)).copied());
                waiting.extend(targets.iter().flatten());
            }
        }
        let expected: Vec<_> = objects
            .keys()
            .copied()
            .filter(|it| !needed.contains(it) && !destroyed.contains(it))
            .collect();
        assert_eq!(running.collect(), expected);
        objects.retain(|id, _| needed.contains(id));
        fields.retain(|(id, _), _| needed.contains(id));
        for (id, object) in &objects {
            assert_eq!(running.number(*object), *id);
            let next: Option<Object> = running.call("Node.Following", (*object,));
            let expected = fields.get(&(*id, false)).copied().unwrap_or(-1);
            assert_eq!(running.number(next), expected);
        }
    }
    assert!(next_id > 500 && !objects.is_empty());
}
