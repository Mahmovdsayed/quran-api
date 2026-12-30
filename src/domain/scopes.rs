#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OAuthScope {
    ContentQuranRead,
    ContentTranslationsRead,
    ContentTafsirsRead,
    ContentAudioRead,
    ContentHadithRead,
    ContentAnswersRead,
    ContentMetadataRead,
    QiraatRead,
    QuranReflectRead,
    Search,
}

impl OAuthScope {
    pub fn as_str(self, legacy_content: bool) -> &'static str {
        if legacy_content {
            match self {
                | Self::ContentQuranRead
                | Self::ContentTranslationsRead
                | Self::ContentTafsirsRead
                | Self::ContentAudioRead
                | Self::ContentHadithRead
                | Self::ContentAnswersRead
                | Self::ContentMetadataRead => "content",
                Self::QiraatRead => "qiraat.read",
                Self::QuranReflectRead => "quran_reflect.read",
                Self::Search => "search",
            }
        } else {
            match self {
                Self::ContentQuranRead => "content.quran.read",
                Self::ContentTranslationsRead => "content.translations.read",
                Self::ContentTafsirsRead => "content.tafsirs.read",
                Self::ContentAudioRead => "content.audio.read",
                Self::ContentHadithRead => "content.hadith.read",
                Self::ContentAnswersRead => "content.answers.read",
                Self::ContentMetadataRead => "content.metadata.read",
                Self::QiraatRead => "qiraat.read",
                Self::QuranReflectRead => "quran_reflect.read",
                Self::Search => "search",
            }
        }
    }
}
