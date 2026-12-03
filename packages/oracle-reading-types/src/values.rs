//! Borrowed amount and change-value roles (´def:rvalues:amount´) (´def:rvalues:changes´).

use crate::{ActId, ActorName, CommitmentWord, DeclaredWord, KeySetName, RootName, TokenAsset};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AmountRef<'a> {
    magnitude: &'a [u8],
}

impl<'a> AmountRef<'a> {
    pub const fn from_magnitude(magnitude: &'a [u8]) -> Self {
        Self { magnitude }
    }

    pub const fn magnitude(self) -> &'a [u8] {
        self.magnitude
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrameAmount<'a>(AmountRef<'a>);

impl<'a> FrameAmount<'a> {
    pub const fn from_magnitude(magnitude: &'a [u8]) -> Self {
        Self(AmountRef::from_magnitude(magnitude))
    }

    pub const fn amount(self) -> AmountRef<'a> {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GrossAmount<'a>(AmountRef<'a>);

impl<'a> GrossAmount<'a> {
    pub const fn from_magnitude(magnitude: &'a [u8]) -> Self {
        Self(AmountRef::from_magnitude(magnitude))
    }

    pub const fn amount(self) -> AmountRef<'a> {
        self.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NewRow<'a> {
    pub asset: TokenAsset,
    pub gross: GrossAmount<'a>,
    pub sets: &'a [KeySetName],
}

#[derive(Clone, Copy, Debug)]
pub struct Increment<'a> {
    pub asset: TokenAsset,
    pub amount: GrossAmount<'a>,
}

#[derive(Clone, Copy, Debug)]
pub struct Replacement<'a> {
    pub asset: TokenAsset,
    pub sets: &'a [KeySetName],
}

#[derive(Clone, Copy, Debug)]
pub struct OriginValues<'a> {
    pub word: CommitmentWord,
    pub new_rows: &'a [NewRow<'a>],
}

#[derive(Clone, Copy, Debug)]
pub struct EntryValues<'a> {
    pub word: CommitmentWord,
    pub new_rows: &'a [NewRow<'a>],
    pub increments: &'a [Increment<'a>],
    pub replacements: &'a [Replacement<'a>],
}

#[derive(Clone, Copy, Debug)]
pub struct FrameRow<'a> {
    pub author: ActorName,
    pub amount: FrameAmount<'a>,
}

#[derive(Clone, Copy, Debug)]
pub struct Act {
    pub id: ActId,
    pub author: ActorName,
}

#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub author: ActorName,
    pub asset: TokenAsset,
}

#[derive(Clone, Copy, Debug)]
pub struct ActWords<'a> {
    pub act: ActId,
    pub words: &'a [DeclaredWord],
}

#[derive(Clone, Copy, Debug)]
pub struct Operands<'a> {
    pub root: RootName,
    pub frame: &'a [FrameRow<'a>],
    pub q: &'a [Act],
    pub a: &'a [Act],
    pub openings: &'a [Opening],
    pub words: &'a [ActWords<'a>],
}

#[derive(Clone, Copy, Debug)]
pub enum Coordinate<'a> {
    Present(NewRow<'a>),
    Absent(TokenAsset),
}

impl Coordinate<'_> {
    pub const fn asset(&self) -> TokenAsset {
        match self {
            Self::Present(row) => row.asset,
            Self::Absent(asset) => *asset,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NamedWords<'a> {
    pub name: KeySetName,
    pub words: &'a [DeclaredWord],
}

#[derive(Clone, Copy, Debug)]
pub enum PositionInput<'a> {
    Carried {
        rows: &'a [Coordinate<'a>],
        sets: &'a [NamedWords<'a>],
        following_word: CommitmentWord,
    },
    Proposed {
        rows: &'a [Coordinate<'a>],
        sets: &'a [NamedWords<'a>],
        proposed_word: CommitmentWord,
    },
    Absent,
    Unavailable,
}

impl<'a> PositionInput<'a> {
    pub const fn selected(
        &self,
    ) -> Option<(&'a [Coordinate<'a>], &'a [NamedWords<'a>], CommitmentWord)> {
        match self {
            Self::Carried {
                rows,
                sets,
                following_word,
            } => Some((rows, sets, *following_word)),
            Self::Proposed {
                rows,
                sets,
                proposed_word,
            } => Some((rows, sets, *proposed_word)),
            Self::Absent | Self::Unavailable => None,
        }
    }
}
