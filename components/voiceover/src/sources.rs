//! Each origin must produce the byte string pinned in packs.rs.
//! Never assemble an archive out of parts from the uncompressed file plan.
use crate::{
    download::{Origin, Site},
    packs::{Asset, Pack, VOCOS},
};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Auto,
    ModelScope,
    GitHub,
    HuggingFace,
}

pub fn origins(pack: Pack, asset: Asset, files: bool) -> Vec<Origin> {
    let name = asset.0;
    if !files {
        let group = if name == VOCOS.0 {
            "vocoder-models"
        } else {
            "tts-models"
        };
        let gh = (
            Site::GitHub,
            format!("https://github.com/k2-fsa/sherpa-onnx/releases/download/{group}/{name}"),
        );
        if pack == Pack::Kokoro {
            return vec![gh];
        }
        let revision = "3521abba78056fb6a8b086f37e30d48679184a1f";
        return vec![
            (
                Site::ModelScope,
                format!(
                    "https://modelscope.cn/models/lexuan/sherpa-onnx-tts-models/resolve/{revision}/{name}"
                ),
            ),
            gh,
        ];
    }
    let ms = |repo: &str, path: &str| {
        (
            Site::ModelScope,
            format!("https://modelscope.cn/models/{repo}/{path}"),
        )
    };
    let hf = |repo: &str, path: &str| {
        (
            Site::HuggingFace,
            format!("https://huggingface.co/{repo}/{path}"),
        )
    };
    match pack {
        Pack::Kokoro => {
            let mut entries = Vec::new();
            if name != "lexicon-zh.txt" || asset == crate::lexicon::BASE {
                entries.push(ms(
                    "Lorqa/kokoro-multi-lang-v1_1/resolve/1c08dcb49d9e5446de6b848626e1354efb47b8c1",
                    name,
                ));
            }
            if asset == crate::lexicon::BASE {
                return entries;
            }
            entries.push(hf("csukuangfj/kokoro-multi-lang-v1_1/resolve/ab6064781289267ddf04cba00aeb701911449da0",name));
            entries
        }
        Pack::Zip => {
            let file = match name {
                "encoder.int8.onnx" => Some("text_encoder_int8.onnx"),
                "decoder.int8.onnx" => Some("fm_decoder_int8.onnx"),
                "tokens.txt" => Some("tokens.txt"),
                _ => None,
            };
            let community = ms(
                "finchxu/sherpa-onnx-zipvoice-distill-int8-zh-en-emilia/resolve/ac2d909cc307f8b7840aae7da2af825f966daf22",
                name,
            );
            if let Some(file) = file {
                vec![
                    ms(
                        "k2-fsa/ZipVoice/resolve/f5804d50a404da3c1fbb1208cd0f3e5abdbd9c5b/zipvoice_distill",
                        file,
                    ),
                    hf(
                        "k2-fsa/ZipVoice/resolve/889dd609a42f0de9cf9aac335eae42677becb1b9/zipvoice_distill",
                        file,
                    ),
                    community,
                ]
            } else if name == VOCOS.0 {
                let mut entries = origins(pack, asset, false);
                entries.insert(0, community);
                entries.push(hf("DannyINTJ/neuvatar-models/resolve/2f6dbfb539eb01aa8f44b2403dfee69321eb4d25/vocoder",name));
                entries
            } else {
                vec![
                    community,
                    hf(
                        "DannyINTJ/neuvatar-models/resolve/2f6dbfb539eb01aa8f44b2403dfee69321eb4d25/zipvoice-distill-int8",
                        name,
                    ),
                ]
            }
        }
    }
}

impl Mode {
    pub const ALL: [Self; 4] = [
        Self::Auto,
        Self::ModelScope,
        Self::GitHub,
        Self::HuggingFace,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::ModelScope => "modelscope",
            Self::GitHub => "github",
            Self::HuggingFace => "huggingface",
        }
    }
    pub fn parse(value: Option<&str>) -> Self {
        Self::ALL
            .into_iter()
            .find(|m| Some(m.key()) == value)
            .unwrap_or_default()
    }
    pub fn accepts(self, site: Site) -> bool {
        matches!(
            (self, site),
            (Self::Auto, _)
                | (Self::ModelScope, Site::ModelScope)
                | (Self::GitHub, Site::GitHub)
                | (Self::HuggingFace, Site::HuggingFace)
        )
    }
    pub fn files(self, pack: Pack) -> bool {
        match self {
            Self::GitHub => false,
            Self::HuggingFace => true,
            Self::Auto | Self::ModelScope => pack == Pack::Kokoro,
        }
    }
}
