use crate::models::KanaItem;

type RawKana = (&'static str, &'static str, &'static str, &'static str);

/// 46 basic Gojūon + 25 Dakuten/Handakuten Hiragana (71 items).
const HIRAGANA_ROWS: &[RawKana] = &[
    // Hàng A (5)
    (
        "あ",
        "a",
        "Hàng A",
        "Đọc như 'a' trong 'ba' — nét cong giống chữ A.",
    ),
    (
        "い",
        "i",
        "Hàng A",
        "Đọc như 'i' trong 'đi' — hai nét đứng cạnh nhau.",
    ),
    (
        "う",
        "u",
        "Hàng A",
        "Đọc như 'ư/u' môi mở nhẹ, không chu môi mạnh.",
    ),
    ("え", "e", "Hàng A", "Đọc như 'ê/e' nhẹ, gọn miệng."),
    (
        "お",
        "o",
        "Hàng A",
        "Đọc như 'ô' gọn — có dấu chấm nhỏ bên phải.",
    ),
    // Hàng K (5)
    ("か", "ka", "Hàng K", "Đọc 'ca' nhẹ, không bật hơi mạnh."),
    (
        "き",
        "ki",
        "Hàng K",
        "Đọc 'ki' — hai gạch ngang như chìa khóa (key).",
    ),
    (
        "く",
        "ku",
        "Hàng K",
        "Đọc 'cư/cu' — hình mỏ chim cúc cu (<).",
    ),
    ("け", "ke", "Hàng K", "Đọc 'kê/ke' — giống chữ K cách điệu."),
    (
        "こ",
        "ko",
        "Hàng K",
        "Đọc 'cô' — hai nét song song trên dưới.",
    ),
    // Hàng S (5)
    ("さ", "sa", "Hàng S", "Đọc 'xa' nhẹ, đầu lưỡi gần lợi trên."),
    (
        "し",
        "shi",
        "Hàng S",
        "Đọc 'si/shi' mềm — giống lưỡi câu (she).",
    ),
    ("す", "su", "Hàng S", "Đọc 'xư' gọn, âm 'u' lướt nhẹ."),
    (
        "せ",
        "se",
        "Hàng S",
        "Đọc 'xê/xe' — nét ngang dài như ghế ngồi.",
    ),
    ("そ", "so", "Hàng S", "Đọc 'xô' — nét zíc-zắc liền mạch."),
    // Hàng T (5)
    (
        "た",
        "ta",
        "Hàng T",
        "Đọc 'ta' — trông giống chữ 't' và 'a' ghép lại.",
    ),
    ("ち", "chi", "Hàng T", "Đọc 'chi' rõ — giống số 5 ngược."),
    (
        "つ",
        "tsu",
        "Hàng T",
        "Đọc 'txư' ngắn, đầu lưỡi chạm lợi bật nhẹ.",
    ),
    (
        "て",
        "te",
        "Hàng T",
        "Đọc 'tê/te' — hình cánh tay (te = tay).",
    ),
    (
        "と",
        "to",
        "Hàng T",
        "Đọc 'tô' — hình ngón chân có gai cắm vào.",
    ),
    // Hàng N (5)
    (
        "な",
        "na",
        "Hàng N",
        "Đọc 'na' — có nút thắt nhỏ ở góc dưới.",
    ),
    (
        "に",
        "ni",
        "Hàng N",
        "Đọc 'ni' — một nét dọc bên trái và 'こ' bên phải.",
    ),
    (
        "ぬ",
        "nu",
        "Hàng N",
        "Đọc 'nư/nu' — nét xoắn như sợi mì (noodle).",
    ),
    (
        "ね",
        "ne",
        "Hàng N",
        "Đọc 'nê/ne' — nét dọc kèm vòng xoắn như đuôi mèo (neko).",
    ),
    (
        "の",
        "no",
        "Hàng N",
        "Đọc 'nô' — vòng xoắn đơn như biển báo cấm (No).",
    ),
    // Hàng H (5)
    (
        "は",
        "ha",
        "Hàng H",
        "Đọc 'ha' (làm trợ từ đọc 'wa') — có vòng nhỏ bên phải.",
    ),
    (
        "ひ",
        "hi",
        "Hàng H",
        "Đọc 'hi' — đường cong như nụ cười 'hihi'.",
    ),
    (
        "ふ",
        "fu",
        "Hàng H",
        "Đọc giữa 'hư' và 'phư', thổi nhẹ qua hai môi.",
    ),
    (
        "へ",
        "he",
        "Hàng H",
        "Đọc 'hê/he' (làm trợ từ đọc 'e') — hình ngọn núi.",
    ),
    (
        "ほ",
        "ho",
        "Hàng H",
        "Đọc 'hô' — giống 'は' nhưng thêm một gạch ngang trên đầu.",
    ),
    // Hàng M (5)
    (
        "ま",
        "ma",
        "Hàng M",
        "Đọc 'ma' — hai gạch ngang và vòng tròn dưới cùng.",
    ),
    (
        "み",
        "mi",
        "Hàng M",
        "Đọc 'mi' — trông giống số 21 nối liền.",
    ),
    (
        "む",
        "mu",
        "Hàng M",
        "Đọc 'mư/mu' — có dấu phẩy nhỏ như tiếng bò 'mò'.",
    ),
    (
        "め",
        "me",
        "Hàng M",
        "Đọc 'mê/me' — giống 'ぬ' nhưng không có vòng xoắn đuôi.",
    ),
    (
        "も",
        "mo",
        "Hàng M",
        "Đọc 'mô' — lưỡi câu có hai gạch ngang (more).",
    ),
    // Hàng Y (3)
    (
        "や",
        "ya",
        "Hàng Y",
        "Đọc 'da/ya' nhẹ — giống đầu con bò yak.",
    ),
    (
        "ゆ",
        "yu",
        "Hàng Y",
        "Đọc 'du/yu' — giống con cá bơi trong vòng tròn.",
    ),
    (
        "よ",
        "yo",
        "Hàng Y",
        "Đọc 'dô/yo' — giống hình con quay yo-yo.",
    ),
    // Hàng R (5)
    (
        "ら",
        "ra",
        "Hàng R",
        "Đọc 'ra/la' nhẹ (đầu lưỡi chạm nhẹ lợi, không rung mạnh).",
    ),
    (
        "り",
        "ri",
        "Hàng R",
        "Đọc 'ri/li' nhẹ — hai nét đứng giống lá sậy (reed).",
    ),
    (
        "る",
        "ru",
        "Hàng R",
        "Đọc 'rư/lư' — giống số 3 có vòng tròn ở đuôi.",
    ),
    (
        "れ",
        "re",
        "Hàng R",
        "Đọc 'rê/lê' — giống 'ね' nhưng đuôi hất ra ngoài.",
    ),
    (
        "ろ",
        "ro",
        "Hàng R",
        "Đọc 'rô/lô' — giống số 3 không có vòng tròn ở đuôi.",
    ),
    // Hàng W & N (3)
    (
        "わ",
        "wa",
        "Hàng W & N",
        "Đọc 'oa/wa' — nét dọc và đường cong tròn bụng.",
    ),
    (
        "を",
        "wo",
        "Hàng W & N",
        "Trợ từ tân ngữ, thường đọc là 'ô' (gõ: wo).",
    ),
    (
        "ん",
        "n",
        "Hàng W & N",
        "Âm mũi 'n/ng/m' tùy âm sau — giống chữ 'n' viết tay.",
    ),
    // Biến âm G (5)
    ("が", "ga", "Biến âm G", "か + tenten (゛) → đọc 'ga' mềm."),
    (
        "ぎ",
        "gi",
        "Biến âm G",
        "き + tenten (゛) → đọc 'ghi' (không đọc 'di').",
    ),
    ("ぐ", "gu", "Biến âm G", "く + tenten (゛) → đọc 'gư/gu'."),
    ("げ", "ge", "Biến âm G", "け + tenten (゛) → đọc 'ghê/ghe'."),
    ("ご", "go", "Biến âm G", "こ + tenten (゛) → đọc 'gô'."),
    // Biến âm Z (5)
    (
        "ざ",
        "za",
        "Biến âm Z",
        "さ + tenten (゛) → đọc 'da/za' rung nhẹ.",
    ),
    (
        "じ",
        "ji",
        "Biến âm Z",
        "し + tenten (゛) → đọc 'ji/di' mềm.",
    ),
    (
        "ず",
        "zu",
        "Biến âm Z",
        "す + tenten (゛) → đọc 'dư/zư' rung nhẹ.",
    ),
    (
        "ぜ",
        "ze",
        "Biến âm Z",
        "せ + tenten (゛) → đọc 'dê/zê' rung nhẹ.",
    ),
    (
        "ぞ",
        "zo",
        "Biến âm Z",
        "そ + tenten (゛) → đọc 'dô/zô' rung nhẹ.",
    ),
    // Biến âm D (5)
    ("だ", "da", "Biến âm D", "た + tenten (゛) → đọc 'đa' rõ."),
    (
        "ぢ",
        "ji",
        "Biến âm D",
        "ち + tenten (゛) → đọc giống 'じ' (gõ: di).",
    ),
    (
        "づ",
        "zu",
        "Biến âm D",
        "つ + tenten (゛) → đọc giống 'ず' (gõ: du).",
    ),
    ("で", "de", "Biến âm D", "て + tenten (゛) → đọc 'đê/đe'."),
    ("ど", "do", "Biến âm D", "と + tenten (゛) → đọc 'đô'."),
    // Biến âm B (5)
    ("ば", "ba", "Biến âm B", "は + tenten (゛) → đọc 'ba'."),
    ("び", "bi", "Biến âm B", "ひ + tenten (゛) → đọc 'bi'."),
    ("ぶ", "bu", "Biến âm B", "ふ + tenten (゛) → đọc 'bư/bu'."),
    ("べ", "be", "Biến âm B", "へ + tenten (゛) → đọc 'bê/be'."),
    ("ぼ", "bo", "Biến âm B", "ほ + tenten (゛) → đọc 'bô'."),
    // Bán âm P (5)
    (
        "ぱ",
        "pa",
        "Bán âm P",
        "は + maru (゜) → đọc 'pa' bật hơi nhẹ.",
    ),
    (
        "ぴ",
        "pi",
        "Bán âm P",
        "ひ + maru (゜) → đọc 'pi' bật hơi nhẹ.",
    ),
    (
        "ぷ",
        "pu",
        "Bán âm P",
        "ふ + maru (゜) → đọc 'pư/pu' bật hơi nhẹ.",
    ),
    (
        "ぺ",
        "pe",
        "Bán âm P",
        "へ + maru (゜) → đọc 'pê/pe' bật hơi nhẹ.",
    ),
    (
        "ぽ",
        "po",
        "Bán âm P",
        "ほ + maru (゜) → đọc 'pô' bật hơi nhẹ.",
    ),
];

/// 46 basic Gojūon + 25 Dakuten/Handakuten Katakana (71 items).
const KATAKANA_ROWS: &[RawKana] = &[
    // Hàng A (5)
    (
        "ア",
        "a",
        "Hàng A",
        "Đọc 'a' — giống lưỡi rìu (axe), nét góc cạnh.",
    ),
    (
        "イ",
        "i",
        "Hàng A",
        "Đọc 'i' — giống chữ I nghiêng hoặc chân giá vẽ.",
    ),
    (
        "ウ",
        "u",
        "Hàng A",
        "Đọc 'ư/u' — giống 'う' nhưng góc cạnh vuông vức.",
    ),
    (
        "エ",
        "e",
        "Hàng A",
        "Đọc 'ê/e' — giống chữ I hoa (cửa thang máy).",
    ),
    (
        "オ",
        "o",
        "Hàng A",
        "Đọc 'ô' — giống hình người giơ tay hát opera.",
    ),
    // Hàng K (5)
    (
        "カ",
        "ka",
        "Hàng K",
        "Đọc 'ca' — giống 'か' bỏ dấu chấm bên phải.",
    ),
    (
        "キ",
        "ki",
        "Hàng K",
        "Đọc 'ki' — hai gạch ngang và một trục xiên như chìa khóa.",
    ),
    (
        "ク",
        "ku",
        "Hàng K",
        "Đọc 'cư/cu' — giống số 7 có thêm nét phẩy nhỏ.",
    ),
    (
        "ケ",
        "ke",
        "Hàng K",
        "Đọc 'kê/ke' — trông giống chữ K viết nghiêng.",
    ),
    (
        "コ",
        "ko",
        "Hàng K",
        "Đọc 'cô' — hình góc vuông (corner) mở sang trái.",
    ),
    // Hàng S (5)
    (
        "サ",
        "sa",
        "Hàng S",
        "Đọc 'xa' — một nét ngang và hai nét đứng như hàng rào.",
    ),
    (
        "シ",
        "shi",
        "Hàng S",
        "Đọc 'si/shi' — 2 chấm xếp dọc, nét dài hất TỪ DƯỚI LÊN.",
    ),
    (
        "ス",
        "su",
        "Hàng S",
        "Đọc 'xư' — hình người đang chạy nhanh.",
    ),
    (
        "セ",
        "se",
        "Hàng S",
        "Đọc 'xê/xe' — phiên bản góc cạnh của 'せ'.",
    ),
    (
        "ソ",
        "so",
        "Hàng S",
        "Đọc 'xô' — 1 chấm trên, nét dài phẩy TỪ TRÊN XUỐNG.",
    ),
    // Hàng T (5)
    (
        "タ",
        "ta",
        "Hàng T",
        "Đọc 'ta' — giống 'ク' có thêm nét gạch ngang ở giữa.",
    ),
    (
        "チ",
        "chi",
        "Hàng T",
        "Đọc 'chi' — giống chữ '千' (nghìn) hơi nghiêng.",
    ),
    (
        "ツ",
        "tsu",
        "Hàng T",
        "Đọc 'txư' — 2 chấm xếp ngang, nét dài phẩy TỪ TRÊN XUỐNG.",
    ),
    (
        "テ",
        "te",
        "Hàng T",
        "Đọc 'tê/te' — hai nét ngang trên một trụ đứng như chữ T.",
    ),
    (
        "ト",
        "to",
        "Hàng T",
        "Đọc 'tô' — cột gỗ (totem) có nhánh chỉ sang phải.",
    ),
    // Hàng N (5)
    (
        "ナ",
        "na",
        "Hàng N",
        "Đọc 'na' — giống dấu cộng (+) với chân hơi cong trái.",
    ),
    (
        "ニ",
        "ni",
        "Hàng N",
        "Đọc 'ni' — hai gạch ngang như số 2 (ni) trong tiếng Nhật.",
    ),
    ("ヌ", "nu", "Hàng N", "Đọc 'nư/nu' — giống đôi đũa gắp mì."),
    (
        "ネ",
        "ne",
        "Hàng N",
        "Đọc 'nê/ne' — giống tổ chim (nest) trên cành cây.",
    ),
    (
        "ノ",
        "no",
        "Hàng N",
        "Đọc 'nô' — một nét phẩy chéo đơn giản.",
    ),
    // Hàng H (5)
    (
        "ハ",
        "ha",
        "Hàng H",
        "Đọc 'ha' — hai nét chéo giống mái nhà (house).",
    ),
    (
        "ヒ",
        "hi",
        "Hàng H",
        "Đọc 'hi' — nét ngang tựa vào nét móc góc vuông.",
    ),
    (
        "フ",
        "fu",
        "Hàng H",
        "Đọc giữa 'hư' và 'phư' — một nét gập như cánh chim.",
    ),
    (
        "ヘ",
        "he",
        "Hàng H",
        "Đọc 'hê/he' — gần giống hệt Hiragana 'へ' nhưng sắc cạnh hơn.",
    ),
    (
        "ホ",
        "ho",
        "Hàng H",
        "Đọc 'hô' — giống dấu thập có hai chấm hai bên như cây thông.",
    ),
    // Hàng M (5)
    (
        "マ",
        "ma",
        "Hàng M",
        "Đọc 'ma' — nét gập trên cùng và chấm nhỏ phía dưới.",
    ),
    (
        "ミ",
        "mi",
        "Hàng M",
        "Đọc 'mi' — ba nét ngang song song như ba hàng mi.",
    ),
    (
        "ム",
        "mu",
        "Hàng M",
        "Đọc 'mư/mu' — hình tam giác không khép kín.",
    ),
    (
        "メ",
        "me",
        "Hàng M",
        "Đọc 'mê/me' — nét phẩy dài giao với nét chéo ngắn (như dấu X).",
    ),
    (
        "モ",
        "mo",
        "Hàng M",
        "Đọc 'mô' — hai nét ngang và nét móc vuông, gọn hơn 'も'.",
    ),
    // Hàng Y (3)
    (
        "ヤ",
        "ya",
        "Hàng Y",
        "Đọc 'da/ya' — phiên bản đơn giản, góc cạnh của 'や'.",
    ),
    (
        "ユ",
        "yu",
        "Hàng Y",
        "Đọc 'du/yu' — giống 'コ' có nét đáy kéo dài ra hai bên.",
    ),
    (
        "ヨ",
        "yo",
        "Hàng Y",
        "Đọc 'dô/yo' — giống chữ E quay ngược sang trái.",
    ),
    // Hàng R (5)
    (
        "ラ",
        "ra",
        "Hàng R",
        "Đọc 'ra/la' — giống chiếc ghế bập bênh (rocking chair).",
    ),
    (
        "リ",
        "ri",
        "Hàng R",
        "Đọc 'ri/li' — hai nét đứng song song, giống 'り'.",
    ),
    (
        "ル",
        "ru",
        "Hàng R",
        "Đọc 'rư/lư' — hai nét tách rời như rễ cây (root).",
    ),
    (
        "レ",
        "re",
        "Hàng R",
        "Đọc 'rê/lê' — một nét góc nhọn hất lên bên phải.",
    ),
    (
        "ロ",
        "ro",
        "Hàng R",
        "Đọc 'rô/lô' — hình ô vuông khép kín như chữ '口'.",
    ),
    // Hàng W & N (3)
    (
        "ワ",
        "wa",
        "Hàng W & N",
        "Đọc 'oa/wa' — giống 'ウ' bỏ nét chấm trên đầu.",
    ),
    (
        "ヲ",
        "wo",
        "Hàng W & N",
        "Đọc 'ô' (gõ: wo) — ít dùng trong Katakana hiện đại.",
    ),
    (
        "ン",
        "n",
        "Hàng W & N",
        "Âm mũi 'n' — 1 chấm trên, nét dài hất TỪ DƯỚI LÊN (khác 'ソ').",
    ),
    // Biến âm G (5)
    ("ガ", "ga", "Biến âm G", "カ + tenten (゛) → đọc 'ga' mềm."),
    ("ギ", "gi", "Biến âm G", "キ + tenten (゛) → đọc 'ghi'."),
    ("グ", "gu", "Biến âm G", "ク + tenten (゛) → đọc 'gư/gu'."),
    ("ゲ", "ge", "Biến âm G", "ケ + tenten (゛) → đọc 'ghê/ghe'."),
    ("ゴ", "go", "Biến âm G", "コ + tenten (゛) → đọc 'gô'."),
    // Biến âm Z (5)
    (
        "ザ",
        "za",
        "Biến âm Z",
        "サ + tenten (゛) → đọc 'da/za' rung nhẹ.",
    ),
    (
        "ジ",
        "ji",
        "Biến âm Z",
        "シ + tenten (゛) → đọc 'ji/di' mềm.",
    ),
    (
        "ズ",
        "zu",
        "Biến âm Z",
        "ス + tenten (゛) → đọc 'dư/zư' rung nhẹ.",
    ),
    (
        "ゼ",
        "ze",
        "Biến âm Z",
        "セ + tenten (゛) → đọc 'dê/zê' rung nhẹ.",
    ),
    (
        "ゾ",
        "zo",
        "Biến âm Z",
        "ソ + tenten (゛) → đọc 'dô/zô' rung nhẹ.",
    ),
    // Biến âm D (5)
    ("ダ", "da", "Biến âm D", "タ + tenten (゛) → đọc 'đa' rõ."),
    (
        "ヂ",
        "ji",
        "Biến âm D",
        "チ + tenten (゛) → đọc giống 'ジ' (gõ: di).",
    ),
    (
        "ヅ",
        "zu",
        "Biến âm D",
        "ツ + tenten (゛) → đọc giống 'ズ' (gõ: du).",
    ),
    ("デ", "de", "Biến âm D", "テ + tenten (゛) → đọc 'đê/đe'."),
    ("ド", "do", "Biến âm D", "ト + tenten (゛) → đọc 'đô'."),
    // Biến âm B (5)
    ("バ", "ba", "Biến âm B", "ハ + tenten (゛) → đọc 'ba'."),
    ("ビ", "bi", "Biến âm B", "ヒ + tenten (゛) → đọc 'bi'."),
    ("ブ", "bu", "Biến âm B", "フ + tenten (゛) → đọc 'bư/bu'."),
    ("ベ", "be", "Biến âm B", "ヘ + tenten (゛) → đọc 'bê/be'."),
    ("ボ", "bo", "Biến âm B", "ホ + tenten (゛) → đọc 'bô'."),
    // Bán âm P (5)
    (
        "パ",
        "pa",
        "Bán âm P",
        "ハ + maru (゜) → đọc 'pa' bật hơi nhẹ.",
    ),
    (
        "ピ",
        "pi",
        "Bán âm P",
        "ヒ + maru (゜) → đọc 'pi' bật hơi nhẹ.",
    ),
    (
        "プ",
        "pu",
        "Bán âm P",
        "フ + maru (゜) → đọc 'pư/pu' bật hơi nhẹ.",
    ),
    (
        "ペ",
        "pe",
        "Bán âm P",
        "ヘ + maru (゜) → đọc 'pê/pe' bật hơi nhẹ.",
    ),
    (
        "ポ",
        "po",
        "Bán âm P",
        "ホ + maru (゜) → đọc 'pô' bật hơi nhẹ.",
    ),
];

fn to_items(rows: &[RawKana], script: &str) -> Vec<KanaItem> {
    rows.iter()
        .map(|&(kana, romaji, group_name, mnemonic_vi)| KanaItem {
            kana: kana.to_string(),
            romaji: romaji.to_string(),
            script: script.to_string(),
            group_name: group_name.to_string(),
            mnemonic_vi: mnemonic_vi.to_string(),
        })
        .collect()
}

/// Return the starter Hiragana and/or Katakana chart.
/// - `"hiragana"`: 71 items (46 basic + 25 dakuten/handakuten)
/// - `"katakana"`: 71 items (46 basic + 25 dakuten/handakuten)
/// - `"all"` (or any other value): all 142 items
pub fn list_kana_chart(script: &str) -> Vec<KanaItem> {
    match script.trim().to_ascii_lowercase().as_str() {
        "hiragana" => to_items(HIRAGANA_ROWS, "hiragana"),
        "katakana" => to_items(KATAKANA_ROWS, "katakana"),
        _ => {
            let mut out = Vec::with_capacity(HIRAGANA_ROWS.len() + KATAKANA_ROWS.len());
            out.extend(to_items(HIRAGANA_ROWS, "hiragana"));
            out.extend(to_items(KATAKANA_ROWS, "katakana"));
            out
        }
    }
}
