#![allow(dead_code)]

pub const VOCAB_GZ: &[u8] = include_bytes!("../../../data/vocab_data.json.gz");

pub const GRAMMAR_GZ: &[u8] = include_bytes!("../../../data/grammar_n5_n1.json.gz");

pub const READING_GZ: &[u8] = include_bytes!("../../../data/reading_n5_n1.json.gz");

pub const DICT_GZ: &[u8] = include_bytes!("../../../data/dict_core.json.gz");

pub const KANJI_GZ: &[u8] = include_bytes!("../../../data/kanji_joyo.json.gz");

pub fn gzip_utf8(text: &str) -> Vec<u8> {
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;
    let mut enc = GzEncoder::new(Vec::new(), Compression::fast());
    enc.write_all(text.as_bytes()).unwrap();
    enc.finish().unwrap()
}

pub fn sample_grammar_pack_gz() -> Vec<u8> {
    let json = r#"[
        {
            "id": "g_n5_01",
            "level": "N5",
            "pattern": "〜てから",
            "romaji": "te kara",
            "meaningVi": "Sau khi làm V1 thì làm V2",
            "formation": "Vて + から",
            "explanationVi": "Diễn tả trình tự thời gian giữa hai hành động.",
            "exampleJp": "手を洗ってから、ご飯を食べます。",
            "exampleVi": "Sau khi rửa tay thì ăn cơm.",
            "example2Jp": "仕事が終わってから、飲みに行きます。",
            "example2Vi": "Sau khi xong việc thì đi uống.",
            "blankPromptJp": "手を洗っ（＿＿＿）、ご飯を食べます。"
        },
        {
            "id": "g_n5_02",
            "level": "N5",
            "pattern": "〜ことができる",
            "romaji": "koto ga dekiru",
            "meaningVi": "Có thể làm gì đó",
            "formation": "V辞書形 + ことができる",
            "explanationVi": "Biểu thị khả năng hoặc sự cho phép.",
            "exampleJp": "私は日本語を話すことができる。",
            "exampleVi": "Tôi có thể nói tiếng Nhật.",
            "example2Jp": "ここで泳ぐことができる。",
            "example2Vi": "Có thể bơi ở đây."
        },
        {
            "id": "g_n5_03",
            "level": "N5",
            "pattern": "〜ながら",
            "romaji": "nagara",
            "meaningVi": "Vừa làm A vừa làm B",
            "formation": "Vます + ながら",
            "explanationVi": "Hai hành động xảy ra đồng thời.",
            "exampleJp": "音楽を聞きながら勉強します。",
            "exampleVi": "Vừa nghe nhạc vừa học bài.",
            "example2Jp": "歩きながら話します。",
            "example2Vi": "Vừa đi vừa nói chuyện."
        },
        {
            "id": "g_n5_04",
            "level": "N5",
            "pattern": "〜たい",
            "romaji": "tai",
            "meaningVi": "Muốn làm gì đó",
            "formation": "Vます + たい",
            "explanationVi": "Diễn tả mong muốn của bản thân.",
            "exampleJp": "日本へ行きたいです。",
            "exampleVi": "Tôi muốn đi Nhật Bản.",
            "example2Jp": "寿司を食べたいです。",
            "example2Vi": "Tôi muốn ăn sushi."
        },
        {
            "id": "g_n4_01",
            "level": "N4",
            "pattern": "〜ようにする",
            "romaji": "you ni suru",
            "meaningVi": "Cố gắng tạo thói quen làm gì",
            "formation": "V辞書形/Vない + ようにする",
            "explanationVi": "Thể hiện nỗ lực duy trì một hành động.",
            "exampleJp": "毎日運動するようにしています。",
            "exampleVi": "Tôi cố gắng tập thể dục mỗi ngày.",
            "example2Jp": "遅れないようにします。",
            "example2Vi": "Tôi sẽ cố không đi muộn."
        }
    ]"#;
    gzip_utf8(json)
}

pub fn sample_reading_pack_gz() -> Vec<u8> {
    let json = r#"[
        {
            "id": "read_n5_01",
            "level": "N5",
            "titleJp": "日曜日の予定",
            "titleVi": "Kế hoạch ngày Chủ nhật",
            "passageJp": "今週の日曜日に友達と図書館へ行きます。午前中は日本語を勉強して、昼ごはんは近くのレストランで食べます。",
            "passageFurigana": "今週[こんしゅう]の日曜日[にちようび]に友達[ともだち]と図書館[としょかん]へ行[い]きます。",
            "translationVi": "Chủ nhật tuần này tôi sẽ đi thư viện với bạn. Buổi sáng học tiếng Nhật, buổi trưa ăn ở nhà hàng gần đó.",
            "keyVocab": ["日曜日", "図書館", "予定"],
            "questions": [
                {
                    "questionJp": "日曜日の午前中にどこへ行きますか。",
                    "questionVi": "Sáng Chủ nhật đi đâu?",
                    "options": ["図書館", "病院", "公園", "スーパー"],
                    "correctIndex": 0,
                    "explanationVi": "Bài viết nêu rõ sáng Chủ nhật đi thư viện (図書館) với bạn."
                },
                {
                    "questionJp": "昼ごはんはどこで食べますか。",
                    "questionVi": "Ăn trưa ở đâu?",
                    "options": ["家", "近くのレストラン", "学校", "駅"],
                    "correctIndex": 1,
                    "explanationVi": "昼ごはんは近くのレストランで食べます."
                }
            ]
        },
        {
            "id": "read_n5_02",
            "level": "N5",
            "titleJp": "新しいカメラ",
            "titleVi": "Chiếc máy ảnh mới",
            "passageJp": "きのう駅前の店で新しいカメラを買いました。軽くてとても使いやすいです。来月京都へ旅行に行くとき、たくさん写真を撮りたいです。",
            "passageFurigana": "きのう駅前[えきまえ]の店[みせ]で新[あたら]しいカメラを買[か]いました。",
            "translationVi": "Hôm qua tôi mua máy ảnh mới ở cửa hàng trước ga. Nó nhẹ và rất dễ dùng. Tháng sau đi du lịch Kyoto tôi muốn chụp thật nhiều ảnh.",
            "keyVocab": ["駅前", "軽い", "写真"],
            "questions": [
                {
                    "questionJp": "カメラはどこで買いましたか。",
                    "questionVi": "Mua máy ảnh ở đâu?",
                    "options": ["空港", "駅前の店", "京都", "インターネット"],
                    "correctIndex": 1,
                    "explanationVi": "きのう駅前の店で新しいカメラを買いました."
                },
                {
                    "questionJp": "来月どこへ行きますか。",
                    "questionVi": "Tháng sau đi đâu?",
                    "options": ["東京", "大阪", "京都", "北海道"],
                    "correctIndex": 2,
                    "explanationVi": "来月京都へ旅行に行く."
                }
            ]
        },
        {
            "id": "read_n4_01",
            "level": "N4",
            "titleJp": "早起きの習慣",
            "titleVi": "Thói quen dậy sớm",
            "passageJp": "最近、毎朝六時に起きるようにしています。朝は静かなので、本を読んだり日本語を復習したりするのにぴったりです。",
            "passageFurigana": "最近[さいきん]、毎朝[まいあさ]六時[ろくじ]に起[お]きるようにしています。",
            "translationVi": "Gần đây tôi cố gắng dậy lúc 6 giờ mỗi sáng. Buổi sáng yên tĩnh nên rất thích hợp để đọc sách và ôn tiếng Nhật.",
            "keyVocab": ["習慣", "復習", "静か"],
            "questions": [
                {
                    "questionJp": "筆者は毎朝何時に起きますか。",
                    "questionVi": "Tác giả dậy lúc mấy giờ mỗi sáng?",
                    "options": ["五時", "六時", "七時", "八時"],
                    "correctIndex": 1,
                    "explanationVi": "毎朝六時に起きるようにしています."
                }
            ]
        }
    ]"#;
    gzip_utf8(json)
}
