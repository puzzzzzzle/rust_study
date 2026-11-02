use crate::vec3::Vec3;
use bonsai_bt;

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub enum GameAction {
    IsAlive,
    MoveToPos(Vec3),
    SetPos(Vec3),
}
#[allow(dead_code)]
pub trait GameActionAdaptor {
    fn do_action(&mut self,action: GameAction,delta_time:bonsai_bt::Float) -> (bonsai_bt::Status, bonsai_bt::Float);
}
