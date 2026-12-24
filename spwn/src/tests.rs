#![allow(unused_variables)]

use std::path::PathBuf;

use crate::run_spwn;

#[test]
fn optimize_shared_frame_handler() {
    let [_, level] = run_spwn(
        "on(frame(), !{ 2g.rotate(2g, 10) })".to_string(),
        vec![PathBuf::from("..")],
        true,
    )
    .unwrap();
    let objects: Vec<_> = level
        .split_terminator(';')
        .map(|obj| {
            let mut fields = obj.split(',');
            std::iter::from_fn(|| Some((fields.next()?, fields.next()?)))
                .collect::<std::collections::HashMap<_, _>>()
        })
        .collect();
    let collisions: Vec<_> = objects.iter().filter(|obj| obj["1"] == "1815").collect();
    assert_eq!(collisions.len(), 2);
    let rotation = objects.iter().find(|obj| obj["1"] == "1346").unwrap();
    for collision in collisions {
        assert!(objects.iter().any(|obj| {
            obj["1"] == "1268"
                && obj["57"].split('.').any(|g| g == collision["51"])
                && rotation["57"].split('.').any(|g| g == obj["51"])
        }));
    }
}

macro_rules! run_test {
    {$([$attr:ident])? NAME: $name:ident CODE: $code:literal $(OUTPUT: $output:literal)?} => {
        #[test]
        $(#[$attr])?
        fn $name() {
            let res = match run_spwn($code.to_string(), vec![PathBuf::from("./")], false) {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("{}", e);
                    panic!("test {} failed, see message above", stringify!($name));
                }
            };
            $(assert_eq!(res[0].trim(), $output.trim());)?
        }
    };
}

// just basic parsing
run_test! {
    NAME: basic_parsing
    CODE: r"
#[no_std]
a = 1
b = 2

m = (a, let b, &c) => a + b + c
m(1, 2, 3)

() {
    m(1, 2, 3)
} ()

m2 = (a, b, c) -> @number {
    return a + b + c
}
    "
}

// mutability
run_test! {
    [should_panic]
    NAME: mutability1
    CODE: r"
#[no_std]
a = 1
a += 1
    "
}

run_test! {
    [should_panic]
    NAME: mutability2
    CODE: r"
#[no_std]
a = 1
m = (&b) {
    b += 1
}
m(a)
    "
}

// non-std things
run_test! {
    NAME: print_basic
    CODE: r"
#[no_std]
$.print('Hello')
$.print(r'Hello\nWorld')
    "
    OUTPUT: r"
Hello
Hello\nWorld
    "
}

run_test! {
    NAME: math
    CODE: r"#[no_std] $.print(10 * 2 + 2 * 3^2)"
    OUTPUT: r"38"
}

// std things

// strings
run_test! {
    NAME: string_fmt
    CODE: r"
$.print('Hello {}!'.fmt('world'))
    "
    OUTPUT: r"
Hello world!
    "
}

run_test! {
    NAME: vector_arithmetic
    CODE: r"
a = vec2(6, 8)
b = vec2(2, 3)
$.assert((a + b).dims == [8, 11])
$.assert((a - b).dims == [4, 5])
$.assert((a * b).dims == [12, 24])
$.assert((a / b).dims == [3, 8 / 3])
$.assert((a % b).dims == [0, 2])
$.assert((a ^ b).dims == [36, 512])
$.assert((a /% b).dims == [3, 2])

let v = vec2(6, 8)
v += b
$.assert([v.x, v.y] == [8, 11])
v -= b
v *= b
$.assert(v.dims == [12, 24])
v /= b
v %= b
v ^= b
$.assert(v.dims == [0, 8])
v /%= b
$.assert(v.dims == [0, 2])
v *= 3
$.assert(v.dims == [0, 6] && v.y == 6)
    "
}

// arrays
run_test! {
    NAME: array_predicates
    CODE: r"
arr = [1, 2, 3]
$.assert(arr.filter(() => true) == arr)
$.assert(arr.any((v, i) => v == 2 && i == 1))
$.assert(arr.all((v, i) => v == i + 1))
$.assert(arr.any((v, i, a) => v == a.length && i == 2))
$.assert(arr.all((v, i, a) => a[i] == v))
$.assert(!arr.any(() => false))
$.assert(arr.all(() => true))
$.assert(arr.partition(() => false) == [[], arr])
$.assert(arr.partition((v, i, a) => i == a.length - 1) == [[3], [1, 2]])
$.assert([1, 'a', 2].partition(@number) == [[1, 2], ['a']])
$.assert(arr.partition(>1) == [[2, 3], [1]])
$.assert(arr.partition() == [arr, []])
$.assert([0, 1].partition(v => v) == [[1], [0]])
$.assert([].partition(>1) == [[], []])
$.assert([].all(>1))
$.assert(![].any(>1))
    "
}

run_test! {
    NAME: arr
    CODE: r"
arr = [1, 2, 3, 4]
$.print(arr.filter(>2))
$.print(arr.filter(>=2))
$.print(arr.filter(a => a > 2))
$.assert([1, 'a', 2].filter(@number) == [1, 2])
$.assert(arr.filter((_, i) => i < 2) == [1, 2])
$.assert(arr.filter((_, i, a) => i == a.length - 1) == [4])
$.print(arr.all(a => a > 0))
$.print(arr.all(>0))
    "
    OUTPUT: r"
[3, 4]
[2, 3, 4]
[3, 4]
true
true
    "
}
