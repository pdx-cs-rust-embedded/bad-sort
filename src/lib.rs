#![no_std]

// Thanks to Google Gemini for this code.
/// Insertion sort. O(n**2), but simple. Stable, adaptive.
///
/// # Examples
///
/// ```
/// # use bad_sort::insertion_sort;
/// let mut a = ['b', 'a', 'c'];
/// insertion_sort(&mut a);
/// assert_eq!(a, ['a', 'b', 'c']);
/// ```
pub fn insertion_sort<T: Ord>(slice: &mut [T]) {
    for i in 1..slice.len() {
        // Find the insertion point for slice[i]
        let i_val = &slice[i];
        let insertion_point = slice[..i].partition_point(|x| x <= i_val);
        
        // This performs a highly optimized memmove/shift
        slice[insertion_point..=i].rotate_right(1);
    }
}

// Thanks to Google Gemini for the stability trick.
/// Selection sort. O(n**2), but simple. Stable.
///
/// # Examples
///
/// ```
/// # use bad_sort::selection_sort;
/// let mut a = ['b', 'a', 'c'];
/// selection_sort(&mut a);
/// assert_eq!(a, ['a', 'b', 'c']);
/// ```
pub fn selection_sort<T: Ord>(slice: &mut [T]) {
    let nslice = slice.len();
    for i in 0..nslice {
        let (_, j) = slice[i..]
            .iter()
            .enumerate()
            .map(|(j, x)| (x, j))
            .min()
            .unwrap();
        slice[i..i + j + 1].rotate_right(1);
    }
}
