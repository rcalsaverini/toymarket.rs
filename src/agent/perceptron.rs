use crate::agent::agent::Agent;
use nalgebra::SVector;
use super::agent::LearningAgent;
use super::utils::history::take_history;

#[derive(Clone)]
pub struct PerceptronAgent<const D: usize> {
    pub weights: SVector<f32, D>,
    lambda: f32,
}

impl<const D: usize> PerceptronAgent<D> {
    pub fn new(lambda: f32) -> Self {
        Self { weights: SVector::from_element(0.0), lambda }
    }
}

impl<const D: usize> LearningAgent<D> for PerceptronAgent<D> {
    fn learning_step(&mut self, history: SVector<f32, D>, actual_output: f32) {
        let predicted_output = self.weights.dot(&history);
        let error = actual_output - predicted_output;
        self.weights += self.lambda * error * history;
    }
}

impl<const D: usize> Agent for PerceptronAgent<D> {
    fn decide(&self, history: &[f32]) -> f32 {
        let input = take_history(history);
        let dot = self.weights.dot(&input);
        if dot == 0.0 {
            crate::agent::stupid::StupidAgent.decide(history)
        } else if dot > 0.0 {
            1.0
        } else {
            -1.0
        }
    }

    fn learn(&mut self, _history: &[f32]) {
        // Do nothing
    }
}
