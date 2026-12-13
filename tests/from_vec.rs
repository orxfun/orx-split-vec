use orx_split_vec::{Doubling, Linear, PinnedVec, Recursive, SplitVec};

#[test]
fn doubling_from_vec() {
    // vec capacity <= first fragment capacity
    let mut vec = Vec::with_capacity(4);
    vec.extend(0..4);
    let mut split: SplitVec<usize, Doubling> = vec.into();
    assert_eq!(split.fragments().len(), 1);
    assert_eq!(split.fragments()[0].capacity(), 4);

    for i in 0..4 {
        let p = split.get_ptr(i);
        assert!(p.is_some());
        let p = p.unwrap();
        assert_eq!(i, unsafe { *p });
    }

    for i in 4..33 {
        let p = split.get_ptr(i);
        assert!(p.is_none());
    }

    split.extend(4..5);
    assert_eq!(split.fragments().len(), 2);
    assert_eq!(split.fragments()[0].capacity(), 4);
    assert_eq!(split.fragments()[1].capacity(), 8);

    // vec capacity > first fragment capacity
    let mut vec = Vec::with_capacity(8);
    vec.extend(0..5);
    let mut split: SplitVec<usize, Doubling> = vec.into();
    assert_eq!(split.fragments().len(), 2);
    assert_eq!(split.fragments()[0].capacity(), 4);
    assert_eq!(split.fragments()[1].capacity(), 8);

    for i in 0..5 {
        let p = split.get_ptr(i);
        assert!(p.is_some());
        let p = p.unwrap();
        assert_eq!(i, unsafe { *p });
    }

    for i in 5..12 {
        let p = split.get_ptr(i);
        assert!(p.is_some());
    }

    for i in 12..33 {
        let p = split.get_ptr(i);
        assert!(p.is_none());
    }

    split.extend(5..13);
    assert_eq!(split.fragments().len(), 3);
    assert_eq!(split.fragments()[0].capacity(), 4);
    assert_eq!(split.fragments()[1].capacity(), 8);
    assert_eq!(split.fragments()[2].capacity(), 16);
}

#[test]
fn linear_from_vec() {
    // vec capacity == constant fragment capacity
    let mut vec = Vec::with_capacity(4);
    vec.extend(0..4);
    let mut split: SplitVec<usize, Linear> = vec.into();
    assert_eq!(split.growth().constant_fragment_capacity(), 4);

    for i in 0..4 {
        let p = split.get_ptr(i);
        assert!(p.is_some());
        let p = p.unwrap();
        assert_eq!(i, unsafe { *p });
    }

    for i in 4..33 {
        let p = split.get_ptr(i);
        assert!(p.is_none());
    }

    split.extend(4..5);
    assert_eq!(split.fragments().len(), 2);
    assert_eq!(split.fragments()[0].capacity(), 4);
    assert_eq!(split.fragments()[1].capacity(), 4);

    // vec capacity < constant fragment capacity
    let mut vec = Vec::with_capacity(8);
    vec.extend(0..5);
    let mut split: SplitVec<usize, Linear> = vec.into();
    assert_eq!(split.growth().constant_fragment_capacity(), 8);

    for i in 0..5 {
        let p = split.get_ptr(i);
        assert!(p.is_some());
        let p = p.unwrap();
        assert_eq!(i, unsafe { *p });
    }

    for i in 5..8 {
        let p = split.get_ptr(i);
        assert!(p.is_some());
    }

    for i in 8..33 {
        let p = split.get_ptr(i);
        assert!(p.is_none());
    }

    split.extend(5..17);
    assert_eq!(split.fragments().len(), 3);
    assert_eq!(split.fragments()[0].capacity(), 8);
    assert_eq!(split.fragments()[1].capacity(), 8);
    assert_eq!(split.fragments()[2].capacity(), 8);
}

#[test]
fn recursive_from_vec() {
    // vec capacity <= first fragment capacity
    let mut vec = Vec::with_capacity(4);
    vec.extend(0..4);
    let mut split: SplitVec<usize, Recursive> = vec.into();
    assert_eq!(split.fragments().len(), 1);
    assert_eq!(split.fragments()[0].capacity(), 4);

    for i in 0..4 {
        let p = split.get_ptr(i);
        assert!(p.is_some());
        let p = p.unwrap();
        assert_eq!(i, unsafe { *p });
    }

    for i in 4..33 {
        let p = split.get_ptr(i);
        assert!(p.is_none());
    }

    split.extend(4..5);
    assert_eq!(split.fragments().len(), 2);
    assert_eq!(split.fragments()[0].capacity(), 4);
    assert_eq!(split.fragments()[1].capacity(), 8);

    // vec capacity > first fragment capacity

    let mut vec = Vec::with_capacity(8);
    vec.extend(0..5);
    let mut split: SplitVec<usize, Recursive> = vec.into();
    assert_eq!(split.fragments().len(), 1);
    assert_eq!(split.fragments()[0].capacity(), 8);

    for i in 0..5 {
        let p = split.get_ptr(i);
        assert!(p.is_some());
        let p = p.unwrap();
        assert_eq!(i, unsafe { *p });
    }

    for i in 5..8 {
        let p = split.get_ptr(i);
        assert!(p.is_some());
    }

    for i in 8..33 {
        let p = split.get_ptr(i);
        assert!(p.is_none());
    }

    split.extend(5..25);
    assert_eq!(split.fragments().len(), 3);
    assert_eq!(split.fragments()[0].capacity(), 8);
    assert_eq!(split.fragments()[1].capacity(), 16);
    assert_eq!(split.fragments()[2].capacity(), 32);
}
