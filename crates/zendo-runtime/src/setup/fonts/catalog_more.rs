//! The pins of four more recommended fonts, with the SHA-256 of each file (FONT-1, FONT-3, FONT-7,
//! FONT-8, FONT-11); the list of the fonts is in `catalog.rs`. iA Writer Mono has no releases: its
//! files come from a pinned commit.

use super::{Origin, Part};

const IOSEVKA_TERM_ZIP: &str =
    "https://github.com/be5invis/Iosevka/releases/download/v34.9.1/PkgTTF-IosevkaTerm-34.9.1.zip";
pub(super) const IOSEVKA_TERM: &[Part] = &[
    Part {
        origin: Origin::Zip {
            url: IOSEVKA_TERM_ZIP,
            member: "IosevkaTerm-Regular.ttf",
        },
        file: "IosevkaTerm-Regular.ttf",
        sha256: "430ad4f56c6cd82e4c954efb6dd4b3e2b4cc2b2b1bd4f8143f3d3800096f32b4",
    },
    Part {
        origin: Origin::Zip {
            url: IOSEVKA_TERM_ZIP,
            member: "IosevkaTerm-Bold.ttf",
        },
        file: "IosevkaTerm-Bold.ttf",
        sha256: "de8fa430d7ab8f86a3232b2cef1f9a0d2dd272b2e18810b203bd55d36aa8a9d1",
    },
    Part {
        origin: Origin::Zip {
            url: IOSEVKA_TERM_ZIP,
            member: "IosevkaTerm-Italic.ttf",
        },
        file: "IosevkaTerm-Italic.ttf",
        sha256: "bec34a212454648ee3c2dcbb8ff29a97725cb23abaff782b8c1a6f77436cb66f",
    },
    Part {
        origin: Origin::Zip {
            url: IOSEVKA_TERM_ZIP,
            member: "IosevkaTerm-BoldItalic.ttf",
        },
        file: "IosevkaTerm-BoldItalic.ttf",
        sha256: "6679ec0416e8bab735eb70de77d3622aaed775db62286e3a77ff3a09cc63b8bf",
    },
    Part {
        origin: Origin::Raw(
            "https://raw.githubusercontent.com/be5invis/Iosevka/v34.9.1/LICENSE.md",
        ),
        file: "IosevkaTerm-LICENSE.md",
        sha256: "4ba53c7c1cb39279aae5f8d7d22054c485c71169920e5a36ed098b115e2e3c5d",
    },
];

const FIRA_ZIP: &str =
    "https://github.com/tonsky/FiraCode/releases/download/6.2/Fira_Code_v6.2.zip";
pub(super) const FIRA: &[Part] = &[
    Part {
        origin: Origin::Zip {
            url: FIRA_ZIP,
            member: "ttf/FiraCode-Regular.ttf",
        },
        file: "FiraCode-Regular.ttf",
        sha256: "5992ab9640e2df491b2f609467b1de60e8bc39b2c28db184342a0592d98f6117",
    },
    Part {
        origin: Origin::Zip {
            url: FIRA_ZIP,
            member: "ttf/FiraCode-Bold.ttf",
        },
        file: "FiraCode-Bold.ttf",
        sha256: "41f6554e845e2f5b70adad3950122334b866aac436793b7742ade600067701be",
    },
    Part {
        origin: Origin::Raw("https://raw.githubusercontent.com/tonsky/FiraCode/6.2/LICENSE"),
        file: "FiraCode-LICENSE.txt",
        sha256: "1d41e10031ab125302780a05ec4c91d218e47db0c7e37cf315cce5e608cdc25c",
    },
];

const CASCADIA_ZIP: &str = "https://github.com/microsoft/cascadia-code/releases/download/v2407.24/CascadiaCode-2407.24.zip";
pub(super) const CASCADIA: &[Part] = &[
    Part {
        origin: Origin::Zip {
            url: CASCADIA_ZIP,
            member: "ttf/static/CascadiaCode-Regular.ttf",
        },
        file: "CascadiaCode-Regular.ttf",
        sha256: "c33ef522cdfeff99907fb54f3e97152bb18bfb9b56ec2fef4d4ceec51c8974a4",
    },
    Part {
        origin: Origin::Zip {
            url: CASCADIA_ZIP,
            member: "ttf/static/CascadiaCode-Bold.ttf",
        },
        file: "CascadiaCode-Bold.ttf",
        sha256: "58197c5c3ba2967d4780b0ef8aee72d0cbbfa42885ddede9ec96fa7a1df5aead",
    },
    Part {
        origin: Origin::Zip {
            url: CASCADIA_ZIP,
            member: "ttf/static/CascadiaCode-Italic.ttf",
        },
        file: "CascadiaCode-Italic.ttf",
        sha256: "1f0676937792fe550effeafb7f4622080c2a5d62715d1245d471258fa1a23b8c",
    },
    Part {
        origin: Origin::Zip {
            url: CASCADIA_ZIP,
            member: "ttf/static/CascadiaCode-BoldItalic.ttf",
        },
        file: "CascadiaCode-BoldItalic.ttf",
        sha256: "aff1984cbbdd990137691ae9567b87e7b1190f6a4e146017c6a0893ca4b000e7",
    },
    Part {
        origin: Origin::Raw(
            "https://raw.githubusercontent.com/microsoft/cascadia-code/v2407.24/LICENSE",
        ),
        file: "CascadiaCode-LICENSE.txt",
        sha256: "51882cd3cdba4e16f220f44ddb08a635c38c44ea6e0975db2574f4be6f958238",
    },
];

pub(super) const IA_WRITER: &[Part] = &[
    Part {
        origin: Origin::Raw(
            "https://raw.githubusercontent.com/iaolo/iA-Fonts/c6588670c71e9ac628acc27b72cde4bf12726b7f/iA%20Writer%20Mono/Static/iAWriterMonoS-Regular.ttf",
        ),
        file: "iAWriterMonoS-Regular.ttf",
        sha256: "929605302a57250e712908cb5f6e1ce80c7d0accd5fd2555345f29a5e8d4e30b",
    },
    Part {
        origin: Origin::Raw(
            "https://raw.githubusercontent.com/iaolo/iA-Fonts/c6588670c71e9ac628acc27b72cde4bf12726b7f/iA%20Writer%20Mono/Static/iAWriterMonoS-Bold.ttf",
        ),
        file: "iAWriterMonoS-Bold.ttf",
        sha256: "76aa5b5b4f9091a9c686a2a6fe5ff3495bb791994d7079857e5b24ae98063743",
    },
    Part {
        origin: Origin::Raw(
            "https://raw.githubusercontent.com/iaolo/iA-Fonts/c6588670c71e9ac628acc27b72cde4bf12726b7f/iA%20Writer%20Mono/Static/iAWriterMonoS-Italic.ttf",
        ),
        file: "iAWriterMonoS-Italic.ttf",
        sha256: "c7e7e36e8167bf50f27e46c9cab447d04cc570bd388b998044e2e29f4cebc216",
    },
    Part {
        origin: Origin::Raw(
            "https://raw.githubusercontent.com/iaolo/iA-Fonts/c6588670c71e9ac628acc27b72cde4bf12726b7f/iA%20Writer%20Mono/Static/iAWriterMonoS-BoldItalic.ttf",
        ),
        file: "iAWriterMonoS-BoldItalic.ttf",
        sha256: "b0cf9571234528b0896aacf97eb3ec45712da40b8410c799fa43ea123bc19e35",
    },
    Part {
        origin: Origin::Raw(
            "https://raw.githubusercontent.com/iaolo/iA-Fonts/c6588670c71e9ac628acc27b72cde4bf12726b7f/iA%20Writer%20Mono/LICENSE.md",
        ),
        file: "iAWriterMonoS-LICENSE.md",
        sha256: "2eb84d6d03a9af6e99816f82f50a77c26e7ff6681293f4619cd33a392a8c13b6",
    },
];
