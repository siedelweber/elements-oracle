//! Distinct immutable byte roles (´def:rvalues:names´) (´sig:rvalues:names´).

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RoleLengthError;

macro_rules! role {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
        pub struct $name([u8; 32]);

        impl $name {
            pub const fn from_bytes(bytes: [u8; 32]) -> Self {
                Self(bytes)
            }

            pub const fn as_bytes(&self) -> &[u8; 32] {
                &self.0
            }

            pub fn try_from_slice(bytes: &[u8]) -> Result<Self, RoleLengthError> {
                let bytes: [u8; 32] = bytes.try_into().map_err(|_| RoleLengthError)?;
                Ok(Self(bytes))
            }
        }
    };
}

role!(TokenAsset);
role!(OpaqueTarget);
role!(ActorName);
role!(ActId);
role!(KeySetName);
role!(DeclaredWord);
role!(RootName);
role!(CommitmentWord);

#[cfg(test)]
mod tests {
    use super::*;

    /// ´test:unit:roles-round-trip-and-reject-wrong-lengths´
    #[test]
    fn roles_round_trip_and_reject_wrong_lengths() {
        // (´verif:rvalues:roles´)
        let bytes = core::array::from_fn(|i| i as u8);
        let asset = TokenAsset::from_bytes(bytes);
        assert_eq!(asset.as_bytes(), &bytes);
        assert_eq!(TokenAsset::try_from_slice(&bytes), Ok(asset));
        assert_eq!(
            TokenAsset::try_from_slice(&bytes[..31]),
            Err(RoleLengthError)
        );
        let mut long = bytes.to_vec();
        long.push(1);
        assert_eq!(TokenAsset::try_from_slice(&long), Err(RoleLengthError));
        let target = OpaqueTarget::from_bytes(bytes);
        assert_eq!(target.as_bytes(), &bytes);
        assert_eq!(OpaqueTarget::try_from_slice(&bytes), Ok(target));
        assert_eq!(
            OpaqueTarget::try_from_slice(&bytes[..31]),
            Err(RoleLengthError)
        );
        assert_eq!(OpaqueTarget::try_from_slice(&long), Err(RoleLengthError));
    }
}
