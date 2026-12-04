use serde::{Deserialize, Serialize};
use solana_program::keccak;
use steel::*;

use crate::state::{round_pda, OreAccount};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
pub struct Round {
    /// The round number.
    pub id: u64,

    /// The amount of SOL deployed in each square.
    pub sol: [u64; 25],

    /// The amount of mass deployed in each square.
    pub mass: [u64; 25],

    /// The number of unique miners on each square.
    pub miners: [u64; 25],

    /// The entropy value.
    pub entropy: [u8; 32],

    /// The slot after which this account may be closed.
    pub closes_at: u64,

    /// The amount of ORE distributed as the motherlode reward.
    pub motherlode: u64,

    /// The account to which rent should be returned to when this account is closed.
    pub rent_payer: Pubkey,

    /// The amount of ORE to distribute to miners.
    pub rewards: [u64; 25],

    /// The total SOL collected by the protocol.
    pub protocol_fee: u64,

    /// The total SOL returned to miners.
    pub total_returned: u64,

    /// The total number of unique miners that played in the round.
    pub unique_miners: u64,

    /// The winner of the solo reward.
    pub winner: Pubkey,
}

impl Round {
    pub fn pda(&self) -> (Pubkey, u8) {
        round_pda(self.id)
    }

    pub fn rng(&self) -> Option<u64> {
        if self.entropy == [0; 32] || self.entropy == [u8::MAX; 32] {
            return None;
        }
        let r1 = u64::from_le_bytes(self.entropy[0..8].try_into().unwrap());
        let r2 = u64::from_le_bytes(self.entropy[8..16].try_into().unwrap());
        let r3 = u64::from_le_bytes(self.entropy[16..24].try_into().unwrap());
        let r4 = u64::from_le_bytes(self.entropy[24..32].try_into().unwrap());
        let r = r1 ^ r2 ^ r3 ^ r4;
        Some(r)
    }

    pub fn winning_square(&self, rng: u64) -> usize {
        (rng % 25) as usize
    }

    pub fn top_miner_sample(&self, rng: u64, winning_square: usize) -> u64 {
        if self.sol[winning_square] == 0 {
            return 0;
        }
        rng.reverse_bits() % self.sol[winning_square]
    }

    pub fn calculate_fees(&self, winning_square: usize) -> (u64, u64) {
        let mut admin_fee = 0;
        let mut protocol_fee = 0;
        for (i, &deployed) in self.sol.iter().enumerate() {
            if deployed > 0 {
                let sq_admin = ((deployed / 100) as u64).max(1);
                admin_fee += sq_admin;
                if i != winning_square {
                    protocol_fee += ((deployed.saturating_sub(sq_admin) / 10) as u64).max(1);
                }
            }
        }
        (admin_fee, protocol_fee)
    }

    /// Determines if the reward on a given tile (winning_square) is split under the new reward distribution.
    /// Returns true if the reward is split (bit at winning_square index is 0), false otherwise.
    pub fn is_split_reward(&self, winning_square: usize) -> bool {
        self.distribution_mask() & (1 << winning_square) == 0
    }

    pub fn did_hit_motherlode(&self, rng: u64) -> bool {
        rng.reverse_bits() % 500 == 0
    }

    pub fn total_deployed(&self) -> u64 {
        self.sol.iter().sum()
    }

    pub fn top_miner_reward(&self) -> u64 {
        self.rewards.iter().sum()
    }

    /// Generates a mask that indicates how rewards are distributed on each tile.
    /// The mask is a 32-bit integer where the first 25 bits represent the tiles.
    /// The bits are set to 0 if the reward on that tile is split.
    /// The bits are set to 1 if the reward on that tile is not split.
    /// The mask is generated using a Fisher-Yates shuffle of the rng hash.
    /// The shuffle is done using a Fisher-Yates shuffle for unbiased selection.
    pub fn distribution_mask(&self) -> u32 {
        const BITS: u32 = 10;
        let rng = keccak::hashv(&[self.id.to_le_bytes().as_ref()]);

        // Deterministically select 10 unique indices out of 25 (first 25 bits)
        // using Fisher-Yates shuffle seeded from rng for reproducibility.
        let mut indices: [u8; 25] = [0; 25];
        for i in 0..25 {
            indices[i] = i as u8;
        }

        // Use bytes from the rng hash as randomness source
        let mut randomness = rng.0;
        let mut random_offset = 0;

        // Do a Fisher-Yates shuffle for unbiased selection
        for i in (1..25).rev() {
            // If we've used up all the randomness, rehash (although 32 bytes is plenty for this)
            if random_offset + 2 > randomness.len() {
                // rehash for more randomness (although shouldn't be needed for 25 draws)
                randomness = keccak::hashv(&[&randomness]).0;
                random_offset = 0;
            }
            let mut two_bytes = [0u8; 2];
            two_bytes.copy_from_slice(&randomness[random_offset..random_offset + 2]);
            let r = u16::from_le_bytes(two_bytes);
            let j = (r as usize) % (i + 1);
            indices.swap(i, j);
            random_offset += 2;
        }

        // Set mask bits for the first 10 shuffled indices
        let mut mask: u32 = 0;
        for &idx in &indices[..BITS as usize] {
            mask |= 1 << idx;
        }

        // Only first 25 bits are used, highest 7 bits remain 0
        mask
    }
}

account!(OreAccount, Round);

#[cfg(test)]
mod tests {
    use super::*;

    fn default_round(id: u64) -> Round {
        Round {
            id,
            sol: [0; 25],
            mass: [0; 25],
            miners: [0; 25],
            entropy: [0; 32],
            closes_at: 0,
            motherlode: 0,
            rent_payer: Pubkey::default(),
            rewards: [0; 25],
            protocol_fee: 0,
            total_returned: 0,
            unique_miners: 0,
            winner: Pubkey::default(),
        }
    }

    #[test]
    fn test_min_deploy_keeps_reset_fees_within_deposits() {
        let mut round = default_round(1);
        round.sol = [crate::consts::MIN_DEPLOY_LAMPORTS; 25];
        let deployed = round.total_deployed();
        for winning in 0..25 {
            let (admin_fee, protocol_fee) = round.calculate_fees(winning);
            assert!(
                admin_fee + protocol_fee <= deployed,
                "winning square {winning}: fees {} exceed {deployed}",
                admin_fee + protocol_fee
            );
        }

        round.sol = [crate::consts::MIN_DEPLOY_LAMPORTS - 1; 25];
        let deployed = round.total_deployed();
        let (admin_fee, protocol_fee) = round.calculate_fees(0);
        assert!(admin_fee + protocol_fee > deployed);
    }

    #[test]
    fn test_zero_squares_add_no_reset_fee() {
        let mut round = default_round(1);
        let (admin_fee, protocol_fee) = round.calculate_fees(0);
        assert_eq!(admin_fee, 0);
        assert_eq!(protocol_fee, 0);

        // An unoccupied neighbor contributes nothing. One minimum square stays
        // inside its own deposit for every winning square.
        round.sol[3] = crate::consts::MIN_DEPLOY_LAMPORTS;
        let deployed = round.total_deployed();
        assert_eq!(deployed, crate::consts::MIN_DEPLOY_LAMPORTS);
        for winning in 0..25 {
            let (admin_fee, protocol_fee) = round.calculate_fees(winning);
            assert!(
                admin_fee + protocol_fee <= deployed,
                "winning square {winning}: fees {} exceed {deployed}",
                admin_fee + protocol_fee
            );
        }
    }

    #[test]
    fn test_distribution_mask_has_exactly_10_bits_set() {
        for id in 0..1000 {
            let round = default_round(id);
            let mask = round.distribution_mask();
            assert_eq!(
                mask.count_ones(),
                10,
                "Round {id}: expected 10 bits set, got {}",
                mask.count_ones()
            );
        }
    }

    #[test]
    fn test_distribution_mask_only_uses_first_25_bits() {
        for id in 0..1000 {
            let round = default_round(id);
            let mask = round.distribution_mask();
            assert_eq!(
                mask & !((1u32 << 25) - 1),
                0,
                "Round {id}: bits above position 24 should not be set"
            );
        }
    }

    #[test]
    fn test_distribution_mask_is_deterministic() {
        for id in 0..100 {
            let round = default_round(id);
            let mask1 = round.distribution_mask();
            let mask2 = round.distribution_mask();
            assert_eq!(mask1, mask2, "Round {id}: mask should be deterministic");
        }
    }

    #[test]
    fn test_distribution_mask_values_are_randomized() {
        let mut masks = std::collections::HashSet::new();
        for id in 0..100 {
            let round = default_round(id);
            masks.insert(round.distribution_mask());
        }
        assert!(
            masks.len() > 50,
            "Expected diverse mask values across rounds, only got {} unique values out of 100",
            masks.len()
        );
    }
}
