use std::thread::sleep;
use std::time::Duration;

use crate::actions::{GameAction, GameActionAdaptor};
use crate::vec3::Vec3;
use bonsai_bt;

#[derive(Debug)]
#[allow(dead_code)]
pub struct Character {
    pub id: i32,

    pub health: i32,

    pub pos: Vec3,
    pub speed: f32,
    pub move_target: Option<Vec3>,
}

impl Default for Character {
    fn default() -> Self {
        Character {
            id: 1,
            pos: Vec3::zero(),
            speed: 1.0,
            health: 100,
            move_target: None,
        }
    }
}
#[allow(dead_code)]
impl Character {
    pub fn new(id: i32, pos: &Vec3, speed: f32, health: i32) -> Self {
        Character {
            id,
            health,
            pos: *pos,
            speed,
            move_target: None,
        }
    }
    // -> 是否已经到达, 移动距离
    pub fn advance(&mut self, delta_time: f32) -> (bool, f32) {
        let move_target = match self.move_target {
            None => {
                return (true, 0.0);
            }
            Some(pos) => pos,
        };
        // 计算朝向
        let diff = move_target - self.pos;
        let diff_len = diff.len();

        // 已经到了
        if diff_len == 0.0 {
            return (true, 0.0);
        }
        // 单位向量
        let direction = diff / diff_len;
        // 移动长度
        let move_len = delta_time * self.speed;
        // 提前到达
        if move_len >= diff_len {
            self.pos = move_target;
            self.move_target = None;
            return (true, diff_len);
        }

        // 这两个等价
        // pos.add_vec(&(direction.mul_scalar(delta_time * speed)));
        self.pos = &self.pos + &(direction * (delta_time * self.speed));
        println!(
            "Character {} advance time {}, new pos {}",
            self.id, delta_time, self.pos
        );
        (false, move_len)
    }
    pub fn set_pos(&mut self, pos: &Vec3) -> bool {
        // TODO check
        println!("Character {} set_pos {} -> {}", self.id, self.pos, pos);
        self.pos = *pos;
        true
    }
    pub fn is_alive(&self) -> bool {
        self.health > 0
    }
    // 是否已经到达, 移动距离, 移动时间
    pub fn move_tick(&mut self, delta_time: f32) -> (bool, f32, f32) {
        if self.move_target.is_none() {
            return (true, 0.0, 0.0);
        }
        let curr_move_target = self.move_target.unwrap();

        // 已经到了, 直接成功
        if self.pos == curr_move_target {
            self.move_target = None;
            return (true, 0.0, 0.0);
        }
        // 没有到, 更新位置
        let (arrived, move_len) = self.advance(delta_time);
        let move_time: f32;
        if move_len == 0.0 {
            if arrived {
                move_time = 0.0;
            } else {
                move_time = delta_time;
            }
        } else {
            move_time = move_len / self.speed;
        }
        println!("arrived :{arrived},move_len: {move_len},move_time:{move_time}");
        (arrived, move_len, move_time)
    }
}

impl GameActionAdaptor for Character {
    fn do_action(
        &mut self,
        action: GameAction,
        delta_time: bonsai_bt::Float,
    ) -> (bonsai_bt::Status, bonsai_bt::Float) {
        match action {
            GameAction::IsAlive => {
                if self.is_alive() {
                    (bonsai_bt::Success, delta_time)
                } else {
                    (bonsai_bt::Failure, delta_time)
                }
            }
            GameAction::SetPos(pos) => {
                if self.set_pos(&pos) {
                    (bonsai_bt::Success, delta_time)
                } else {
                    (bonsai_bt::Failure, delta_time)
                }
            }
            GameAction::MoveToPos(pos) => {
                // 这3种方式等价
                // if let Some(ref move_target_val) = self.move_target {
                // if let Some(move_target_val) = self.move_target.as_ref() {
                if let Some(move_target_val) = &self.move_target {
                    if move_target_val != &pos {
                        println!("Character stop old target {move_target_val} and move to {pos}");
                        // 移动中更新目标
                        self.move_target = Some(pos);
                    }
                } else {
                    // 第一次进入, 设置目标
                    self.move_target = Some(pos);
                };
                let (arrived, _move_len, move_time) = self.move_tick(delta_time as f32);
                // sleep(Duration::from_secs_f32(move_time));
                if arrived {
                    (bonsai_bt::Success, delta_time - move_time as f64)
                } else {
                    bonsai_bt::RUNNING
                }
            } // _ => (bonsai_bt::Success, delta_time),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{thread::sleep, time::Duration};

use super::*;
    fn default_behavior() -> bonsai_bt::Behavior<GameAction> {
        bonsai_bt::Sequence(vec![
            bonsai_bt::Action(GameAction::IsAlive),
            bonsai_bt::Action(GameAction::SetPos(Vec3::new(1, 1, 1))),
            bonsai_bt::Action(GameAction::MoveToPos(Vec3::new(600, 7, 6))),
        ])
    }
    #[test]
    fn test_load_dump() -> Result<(), serde_json::Error> {
        let bt = default_behavior();
        let json = serde_json::to_string_pretty(&bt)?;
        println!("{json}");
        let loaded: bonsai_bt::Behavior<GameAction> = serde_json::from_str(&json)?;
        let re_dump = serde_json::to_string_pretty(&loaded)?;
        assert_eq!(json, re_dump);
        Ok(())
    }
    #[test]
    fn test_behavior() {
        let character: Box<dyn GameActionAdaptor> = Box::new(Character::default());
        let mut bt = bonsai_bt::BT::new(default_behavior(), character);
        // let mut bt = bt.with_telemetry(9123).unwrap();
        for frame in 0..10000 {
            println!("frame {} start", frame);
            let event: bonsai_bt::Event = bonsai_bt::UpdateArgs { dt: 1.0 }.into();
            let Some((status, remaing_dt)) = bt.tick(&event, &mut |args, character| {
                character.do_action(*args.action, args.dt)
            }) else {
                println!("tick return null status");
                break;
            };
            println!("frame={frame}, status={status:?}, remain_dt={remaing_dt}");

            if status != bonsai_bt::Running {
                break;
            }
            // sleep(Duration::from_secs_f64(remaing_dt));
        }
    }
}
