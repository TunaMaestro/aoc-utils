#[derive(Debug)]
pub struct FiniteQueue<T: PartialOrd, const N: usize> {
    pub items: [Option<T>; N],
}

impl<T: PartialOrd, const N: usize> FiniteQueue<T, N> {
    pub fn create() -> FiniteQueue<T, N> {
        FiniteQueue {
            items: [const { None }; N],
        }
    }

    pub fn push(&mut self, mut x: T) {
        for i in 0..N {
            match self.items[i].take() {
                Some(mut y) => {
                    if &x > &y {
                        std::mem::swap(&mut x, &mut y);
                    }
                    self.items[i] = Some(y);
                }
                None => {
                    self.items[i] = Some(x);
                    return;
                }
            }
        }
    }
}

impl<T: PartialOrd, const N: usize> IntoIterator for FiniteQueue<T, N> {
    type Item = T;
    type IntoIter = std::iter::Flatten<std::array::IntoIter<Option<T>, N>>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter().flatten()
    }
}

#[cfg(test)]
mod tests {
    use crate::const_queue::FiniteQueue;

    #[test]
    fn test1() {
        let mut a = FiniteQueue::<usize, 5>::create();
        a.push(3);
        a.push(9);

        assert_eq!(a.items, [Some(9), Some(3), None, None, None]);

        a.push(6);
        a.push(2);

        assert_eq!(a.items, [Some(9), Some(6), Some(3), Some(2), None]);
    }
    #[test]
    fn test_overfill() {
        let mut a = FiniteQueue::<usize, 2>::create();
        a.push(3);
        a.push(9);

        assert_eq!(a.items, [Some(9), Some(3)]);

        a.push(6);
        a.push(2);

        assert_eq!(a.items, [Some(9), Some(6)]);
    }
}
