/// Finds the k-th smallest element in a slice using the QuickSelect algorithm.
///
/// This function partially sorts the `slice` in-place such that the element at index `k`
/// is the one that would be in that position in a fully sorted version of the slice.
/// All elements before index `k` are less than or equal to it, and all elements
/// after are greater than or equal to it.
///
/// # Arguments
///
/// * `slice`: A mutable slice of elements that can be ordered.
/// * `k`: The 0-based index of the element to find (e.g., k=0 for the smallest,
///   k=1 for the second smallest).
///
/// # Returns
///
/// * `Some(&mut T)`: A mutable reference to the k-th smallest element.
/// * `None`: If `k` is out of bounds (i.e., `k >= slice.len()`).
///
/// # Complexity
///
/// * **Average Case**: O(n), where $n$ is the number of elements in the slice.
/// * **Worst Case**: O(n^2), which can occur if the chosen pivot is consistently
///     the smallest or largest element. This can be mitigated by choosing a random pivot.
pub fn quick_select<T: Ord>(slice: &mut [T], k: usize) -> Option<&mut T> {
    if k >= slice.len() {
        return None;
    }

    let mut low = 0;
    let mut high = slice.len() - 1;

    // Loop until the partition containing the k-th element is found.
    loop {
        // If the search space is reduced to a single element, that's our answer.
        if low == high {
            return Some(&mut slice[low]);
        }

        // Partition the slice and get the final index of the pivot.
        let pivot_index = partition(slice, low, high);

        match k.cmp(&pivot_index) {
            // The pivot is the k-th element.
            std::cmp::Ordering::Equal => return Some(&mut slice[k]),
            // The k-th element is in the left partition.
            std::cmp::Ordering::Less => high = pivot_index - 1,
            // The k-th element is in the right partition.
            std::cmp::Ordering::Greater => low = pivot_index + 1,
        }
    }
}

/// Partitions a sub-slice `slice[low..=high]` using the Lomuto partition scheme.
///
/// It uses the last element, `slice[high]`, as the pivot. After partitioning, the
/// pivot element is in its final sorted position.
///
/// Returns the final index of the pivot element.
fn partition<T: Ord>(slice: &mut [T], low: usize, high: usize) -> usize {
    // Choose the last element as the pivot.
    let pivot_index = high;
    
    // `i` is the index for the end of the "less than pivot" section.
    let mut i = low;

    // Iterate through the sub-slice (excluding the pivot).
    for j in low..high {
        // If the current element is less than or equal to the pivot...
        if slice[j] <= slice[pivot_index] {
            // ...move it to the "less than pivot" section.
            slice.swap(i, j);
            i += 1;
        }
    }

    // Place the pivot in its final sorted position.
    slice.swap(i, high);
    
    // Return the pivot's final index.
    i
}

fn main() {
    let mut numbers = vec![3, 7, 2, 1, 9, 4, 6, 5, 8];
    
    // Find the median element. For a slice of length 9, the median is the 4th smallest element (0-indexed).
    let k = numbers.len() / 2;
    
    println!("Original array: {:?}", numbers);
    
    if let Some(median) = quick_select(&mut numbers, k) {
        println!("The median (k={}) element is: {}", k, median);
        // Change the value to demonstrate mutability
        *median = 99; 
    }
    
    // The slice is partitioned but not fully sorted.
    // The element at index k (4) is 5. All elements to its left are <= 5,
    // and all elements to its right are >= 5.
    println!("Array after finding median and mutating it: {:?}", numbers);

    println!("---");

    let mut other_numbers = vec![10, 4, 5, 8, 6, 11, 26];
    let k_smallest = 2; // Find the 3rd smallest element (0-indexed k=2)

    println!("Original array: {:?}", other_numbers);
    if let Some(val) = quick_select(&mut other_numbers, k_smallest) {
         println!("The {}-rd smallest element is: {}", k_smallest + 1, val);
    }
    println!("Array after selection: {:?}", other_numbers);
}