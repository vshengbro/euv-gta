use super::*;

/// Inherent implementation of [`MissionManager`].
impl MissionManager {
    /// Launches the next rotating Vice Coast mission and returns its active descriptor.
    ///
    /// # Returns
    ///
    /// - `ActiveMission` - Newly started mission.
    pub fn start_next_mission(&mut self) -> ActiveMission {
        let idx: usize = self.get_next_mission_idx();
        let mission: ActiveMission = build_mission_by_index(idx);
        self.set_next_mission_idx((idx + 1) % MISSION_TEMPLATE_COUNT);
        self.set_active(Some(mission));
        mission
    }

    /// Advances the active mission timer and evaluates checkpoint, escape, heist, taxi, vigilante, rampage, or stunt completion.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `[f32; 3]` - Current player position.
    /// - `u8` - Current Wanted stars.
    /// - `bool` - Whether a stunt jump was completed on this frame.
    /// - `usize` - Remaining living bounty or rampage targets.
    ///
    /// # Returns
    ///
    /// - `MissionTickOutcome` - Checkpoint, completion reward, or failure event.
    pub fn step(
        &mut self,
        dt: f32,
        player_pos: [f32; 3],
        wanted_stars: u8,
        stunt_completed: bool,
        alive_bounties: usize,
    ) -> MissionTickOutcome {
        let mut out: MissionTickOutcome = MissionTickOutcome::default();
        if stunt_completed {
            self.set_stunts_completed(self.get_stunts_completed() + 1);
        }
        let Some(mut mission) = self.get_active() else {
            return out;
        };
        let next_t: f32 = mission.get_time_left() - dt;
        if next_t <= 0.0 {
            self.set_active(None);
            out.set_failed(true);
            return out;
        }
        mission.set_time_left(next_t);
        let tp: [f32; 3] = mission.get_target_pos();
        let dist: f32 = ((player_pos[0] - tp[0]).powi(2) + (player_pos[2] - tp[2]).powi(2)).sqrt();
        let mut finished: bool = false;
        match mission.get_kind() {
            MissionKind::StreetRace => {
                if dist < 13.0 {
                    let done: u32 = mission.get_checkpoints_done() + 1;
                    mission.set_checkpoints_done(done);
                    out.set_checkpoint_hit(true);
                    if done >= mission.get_checkpoints_total() {
                        finished = true;
                    } else {
                        let race_pts: [[f32; 3]; 4] = [
                            [192.0, 0.2, 0.0],
                            [192.0, 0.2, -192.0],
                            [-96.0, 0.2, -192.0],
                            [0.0, 0.2, 0.0],
                        ];
                        let next_pt: [f32; 3] = race_pts[(done as usize) % race_pts.len()];
                        mission.set_target_pos(next_pt);
                    }
                }
            }
            MissionKind::TaxiFare => {
                if dist < 14.0 {
                    let done: u32 = mission.get_checkpoints_done() + 1;
                    mission.set_checkpoints_done(done);
                    out.set_checkpoint_hit(true);
                    if done >= mission.get_checkpoints_total() {
                        finished = true;
                    } else {
                        let taxi_pts: [[f32; 3]; 3] = [
                            [192.0, 0.2, 96.0],
                            [-192.0, 0.2, -96.0],
                            [384.0, 0.2, -96.0],
                        ];
                        let next_pt: [f32; 3] = taxi_pts[(done as usize) % taxi_pts.len()];
                        mission.set_target_pos(next_pt);
                    }
                }
            }
            MissionKind::StuntChallenge => {
                if stunt_completed {
                    finished = true;
                }
            }
            MissionKind::PoliceEscape => {
                if wanted_stars == 0 {
                    finished = true;
                }
            }
            MissionKind::BountyTakedown | MissionKind::Vigilante | MissionKind::Rampage => {
                let total: u32 = mission.get_checkpoints_total();
                let done: u32 = total.saturating_sub(alive_bounties as u32);
                mission.set_checkpoints_done(done);
                if alive_bounties == 0 {
                    finished = true;
                }
            }
            MissionKind::HarborSmuggler | MissionKind::BankHeist | MissionKind::ArmoredTruck => {
                if dist < 16.0 {
                    finished = true;
                }
            }
        }
        if finished {
            out.set_completed_reward(mission.get_reward_cash());
            self.set_completed_count(self.get_completed_count() + 1);
            self.set_active(None);
        } else {
            self.set_active(Some(mission));
        }
        out
    }

    /// Parses an in-game slash command string (with or without leading `/`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw command text.
    ///
    /// # Returns
    ///
    /// - `SlashCommand` - Parsed command action.
    pub fn parse_command(raw: &str) -> SlashCommand {
        parse_command_str(raw)
    }
}
