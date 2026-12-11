//! Borrowed native-field roles for local qualification and supplied reads (´reg:wguide:crates´), (´reg:neguide:modules´).

pub mod read;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RoleLengthError;

macro_rules! native_role {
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

native_role!(NativeAsset);
native_role!(BurnTarget);
native_role!(TransactionId);
native_role!(BlockHash);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OutputSubject {
    pub transaction: TransactionId,
    pub index: u64,
}

impl OutputSubject {
    pub const fn new(transaction: TransactionId, index: u64) -> Self {
        Self { transaction, index }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AssetField {
    Explicit(NativeAsset),
    Confidential,
    Null,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sign {
    Positive,
    Negative,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValueField<'a> {
    Explicit { sign: Sign, magnitude: &'a [u8] },
    Confidential,
    Null,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OutputFields<'a> {
    pub script: &'a [u8],
    pub asset: AssetField,
    pub value: ValueField<'a>,
}

impl<'a> OutputFields<'a> {
    pub const fn new(script: &'a [u8], asset: AssetField, value: ValueField<'a>) -> Self {
        Self {
            script,
            asset,
            value,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InputKind {
    Ordinary,
    PegIn,
    Coinbase,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IssuanceFields<'a> {
    pub input_kind: InputKind,
    pub producer_on_branch: bool,
    pub issuance_present: bool,
    pub blinding_nonce: [u8; 32],
    pub amount: ValueField<'a>,
    pub reissuance_token: ValueField<'a>,
}

impl<'a> IssuanceFields<'a> {
    pub const fn new(
        input_kind: InputKind,
        producer_on_branch: bool,
        issuance_present: bool,
        blinding_nonce: [u8; 32],
        amount: ValueField<'a>,
        reissuance_token: ValueField<'a>,
    ) -> Self {
        Self {
            input_kind,
            producer_on_branch,
            issuance_present,
            blinding_nonce,
            amount,
            reissuance_token,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ´test:unit:roles-preserve-supplied-fields´
    #[test]
    fn roles_preserve_supplied_fields() {
        // (´verif:winputs:roles´)
        let bytes = core::array::from_fn(|i| i as u8);
        assert_ne!(bytes, core::array::from_fn(|i| bytes[31 - i]));
        let asset = NativeAsset::from_bytes(bytes);
        let target = BurnTarget::from_bytes(bytes);
        let transaction = TransactionId::from_bytes(bytes);
        let branch = BlockHash::from_bytes(bytes);
        assert_eq!(asset.as_bytes(), &bytes);
        assert_eq!(target.as_bytes(), &bytes);
        assert_eq!(transaction.as_bytes(), &bytes);
        assert_eq!(branch.as_bytes(), &bytes);
        assert_eq!(NativeAsset::try_from_slice(&bytes), Ok(asset));
        assert_eq!(BurnTarget::try_from_slice(&bytes), Ok(target));
        assert!(BurnTarget::from_bytes([0; 32]) < target);
        assert_eq!(TransactionId::try_from_slice(&bytes), Ok(transaction));
        assert_eq!(BlockHash::try_from_slice(&bytes), Ok(branch));
        for short in [&bytes[..31], &bytes[..0]] {
            assert_eq!(NativeAsset::try_from_slice(short), Err(RoleLengthError));
            assert_eq!(BurnTarget::try_from_slice(short), Err(RoleLengthError));
            assert_eq!(TransactionId::try_from_slice(short), Err(RoleLengthError));
            assert_eq!(BlockHash::try_from_slice(short), Err(RoleLengthError));
        }
        let mut long = bytes.to_vec();
        long.push(1);
        assert_eq!(NativeAsset::try_from_slice(&long), Err(RoleLengthError));
        assert_eq!(BurnTarget::try_from_slice(&long), Err(RoleLengthError));
        assert_eq!(TransactionId::try_from_slice(&long), Err(RoleLengthError));
        assert_eq!(BlockHash::try_from_slice(&long), Err(RoleLengthError));
        assert_ne!(
            OutputSubject::new(transaction, 2),
            OutputSubject::new(transaction, 3)
        );

        let zero = [0, 0];
        let padded_one = [0, 0, 1];
        let wide = [1, 0, 0, 0, 0, 0, 0, 0, 0];
        for magnitude in [&zero[..], &padded_one[..], &wide[..]] {
            let fields = OutputFields::new(
                &bytes,
                AssetField::Explicit(asset),
                ValueField::Explicit {
                    sign: Sign::Positive,
                    magnitude,
                },
            );
            assert_eq!(fields.script, &bytes);
            assert!(
                matches!(fields.value, ValueField::Explicit { magnitude: original, .. } if original == magnitude)
            );
        }
    }
}
