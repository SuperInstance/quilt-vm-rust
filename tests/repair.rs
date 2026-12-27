use quilt_vm::{QuiltVM, Thing};
use std::{cell::RefCell, rc::Rc};

type Op = Box<dyn FnMut(&mut Thing)>;

fn number(t: &mut Thing) -> &mut i64 {
    t.value.as_mut().unwrap().downcast_mut().unwrap()
}

fn read(vm: &QuiltVM) -> Option<i64> {
    vm.view("n", "anyone")?.downcast_ref().copied()
}

/// Random affine effects, undone newest first, checked against a plain list.
#[test]
fn dispose_runs_every_inverse_newest_first() {
    let order = Rc::new(RefCell::new(Vec::new()));
    let mut vm = QuiltVM::new();
    vm.bind("n", 7_i64);
    let mut state = 42_u64;
    let mut want = 7_i64;
    for i in 0..20 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let k = (state >> 60) as i64;
        want = want.wrapping_mul(3).wrapping_add(k);
        let seen = order.clone();
        let forward: Op = Box::new(move |t| *number(t) = number(t).wrapping_mul(3).wrapping_add(k));
        let inverse: Op = Box::new(move |_| seen.borrow_mut().push(i));
        vm.effect("n", forward, inverse).unwrap();
        vm.tick(1.0).unwrap();
    }
    assert_eq!(read(&vm), Some(want));
    vm.dispose("n");
    assert!(order.borrow().iter().copied().eq((0..20).rev()));
}

#[test]
fn a_disposed_thing_gets_no_queued_effect() {
    let ran = Rc::new(RefCell::new(0));
    let mut vm = QuiltVM::new();
    vm.bind("n", 0_i64);
    let seen = ran.clone();
    vm.effect(
        "n",
        Box::new(move |_| *seen.borrow_mut() += 1),
        Box::new(|_| {}),
    )
    .unwrap();
    vm.dispose("n");
    vm.tick(1.0).unwrap();
    assert_eq!(*ran.borrow(), 0);
}

#[test]
fn rebinding_keeps_the_links() {
    let mut vm = QuiltVM::new();
    vm.link("n", "m", "near").unwrap();
    vm.bind("n", 1_i64);
    assert_eq!(vm.things["n"].links["near"], ["m"]);
}

#[test]
fn a_bad_step_does_not_spoil_the_clock() {
    let mut vm = QuiltVM::new();
    assert!(vm.tick(f64::NAN).is_err());
    assert!(vm.tick(-5.0).is_err());
    vm.tick(2.0).unwrap();
    assert_eq!(vm.time, 2.0);
}
