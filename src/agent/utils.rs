use nalgebra::SVector;

pub struct History<'a, const D: usize> {
    data: &'a [f32],
}

impl<const D: usize> History<'_, D> {
    pub fn new(data: &[f32]) -> History<D> {
        History { data }
    }
}

impl<'a, const D: usize> Iterator for History<'a, D> {
    type Item = (SVector<f32, D>, f32);

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

pub mod history {
    use nalgebra::SVector;

    pub fn take_history<const D: usize>(data: &[f32]) -> SVector<f32, D> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nalgebra::SVector;

    #[test]
    fn test_iteration_with_empty_history() {
        let data: Vec<f32> = vec![];
        let history = History::<3> { data: &data };
        for (input, output) in history {
            panic!("Expected no iterations, got one with input {:?} and output {}", input, output);
        }
    }

    #[test]
    fn test_insufficient_data() {
        let data: Vec<f32> = vec![1.0];
        let history = History::<3> { data: &data };
        let expected = vec![(SVector::<f32, 3>::from_vec(vec![0.0, 0.0, 0.0]), 1.0)];
        for (exp, result) in expected.iter().zip(history) {
            assert_eq!(result, *exp);
        }
    }

    #[test]
    fn test_single_iteration() {
        let data = vec![1.0, 2.0];
        let history = History::<3> { data: &data };
        let expected = vec![(SVector::<f32, 3>::from_vec(vec![0.0, 0.0, 0.0]), 1.0)];
        for (exp, result) in expected.iter().zip(history) {
            assert_eq!(result, *exp);
        }
    }

    #[test]
    fn test_multiple_iterations() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let mut history = History::<3> { data: &data };

        let expected = vec![
            (SVector::<f32, 3>::from_vec(vec![3.0, 2.0, 1.0]), 4.0),
            (SVector::<f32, 3>::from_vec(vec![4.0, 3.0, 2.0]), 5.0)
        ];

        for exp in expected {
            let result = history.next().expect("Expected Some value, got None");
            assert_eq!(result, exp);
        }

        assert!(history.next().is_none());
    }

    #[test]
    fn test_take_history_with_insufficient_data() {
        let data = vec![1.0, 2.0];
        let result = history::take_history::<3>(&data);
        assert_eq!(result, SVector::<f32, 3>::from_vec(vec![0.0, 2.0, 1.0]));
    }

    #[test]
    fn test_take_history_with_exact_data() {
        let data = vec![1.0, 2.0, 3.0];
        let result = history::take_history::<3>(&data);
        assert_eq!(result, SVector::<f32, 3>::from_vec(vec![3.0, 2.0, 1.0]));
    }

    #[test]
    fn test_take_history_with_more_data() {
        let data = vec![1.0, 2.0, 3.0, 4.0];
        let result = history::take_history::<3>(&data);
        assert_eq!(result, SVector::<f32, 3>::from_vec(vec![4.0, 3.0, 2.0]));
    }

    #[test]
    fn test_insufficient_data_with_zeros() {
        let data: Vec<f32> = vec![1.0, 2.0];
        let mut history = History::<3> { data: &data };

        if let Some((input, output)) = history.next() {
            assert_eq!(input, SVector::<f32, 3>::from_vec(vec![2.0, 1.0, 0.0]));
            assert_eq!(output, 2.0);
        } else {
            panic!("Expected Some value, got None");
        }
    }
}
