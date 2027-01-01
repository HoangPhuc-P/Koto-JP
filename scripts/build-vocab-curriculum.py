#!/usr/bin/env python3
"""
Build KotoJP JLPT curriculum (N5-N1, 7,115 entries across bite-sized themed lessons)
into data/vocab_data.json.gz (100% offline/reproducible using scripts/.dict_cache/).

Guarantees:
  - Preserves ALL 807 existing curated N3 entries with their EXACT original IDs
    (100% backward-compatible with existing srs_cards, review_logs, user_notes & .kotojp backups).
  - 100% Unicode NFC normalization across all string fields.
  - Accurate Hán Việt readings (curated overrides for multi-reading & corrupted source kanji).
  - Accurate POS classification cross-checked against cached JMdict (0 pure Katakana nouns tagged "Động từ").
  - Real semantic thematic grouping + POS classification for N5, N4, N2, N1 split into ~25-35 words/lesson.
  - Ordered contiguously: N5 -> N4 -> N3 (exact 20 curated lessons) -> N2 -> N1.
  - High-coverage, readable spaced exampleRomaji (>=95% across ALL levels) using explicit furigana
    + cached JMdict/neko readings + verb/adjective de-inflector.
  - Clean, concise, genuinely useful notes (no robotic boilerplate).
"""

from __future__ import annotations

import argparse
import gzip
import hashlib
import io
import json
import re
import sys
import tarfile
import unicodedata
import urllib.request
import zipfile

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8", errors="replace")
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA_DIR = ROOT / "data"
CACHE_DIR = ROOT / "scripts" / ".dict_cache"

NEKO_URLS = {
    "N5": "https://raw.githubusercontent.com/meiiie/hoc-tieng-nhat/main/data/n5.json",
    "N4": "https://raw.githubusercontent.com/meiiie/hoc-tieng-nhat/main/data/n4.json",
    "N2": "https://raw.githubusercontent.com/meiiie/hoc-tieng-nhat/main/data/n2.json",
    "N1": "https://raw.githubusercontent.com/meiiie/hoc-tieng-nhat/main/data/n1.json",
}
NEKO_KANJI_URL = "https://raw.githubusercontent.com/meiiie/hoc-tieng-nhat/main/data/kanji.json"
KANJIDIC_VN_URL = "https://github.com/trungnt2910/KanjiDictVN/releases/download/trungnt2910.hannom.20251225-154650.kanjidic2.2025-345/KANJIDIC_vietnamese.zip"
MAX_FETCH_BYTES = 64 * 1024 * 1024
MAX_TAR_EXTRACT_BYTES = 128 * 1024 * 1024

# Exact SHA-256 of sorted 807 curated N3 IDs to guarantee zero drift.
EXPECTED_N3_IDS_SHA256 = "f1b8d98fdfbe41e018099d4501537abe95b8482d30f92640948ffa08f68b965a"

KATA_ONLY_RE = re.compile(r"^[\u30A0-\u30FFー・]+$")
JP_CHAR_RE = re.compile(r"[\u3040-\u30FF\u4E00-\u9FFF]")

# Curated Hán Việt overrides (identical across build-vocab-curriculum.py and build-dictionary-pack.py).
# Fixes rare accounting/wrong-first/missing readings in open-license sources (kanjidic_vn / neko_kanji).
HANVIET_OVERRIDES: dict[str, str] = {
    # Core multi-reading Joyo kanji (most standard Vietnamese Sino-Vietnamese reading)
    "会": "HỘI", "行": "HÀNH", "重": "TRỌNG", "楽": "LẠC", "長": "TRƯỞNG",
    "大": "ĐẠI", "中": "TRUNG", "分": "PHÂN", "正": "CHÍNH", "生": "SINH",
    "数": "SỐ", "着": "TRƯỚC", "度": "ĐỘ", "調": "ĐIỀU", "便": "TIỆN",
    "率": "SUẤT", "省": "TỈNH", "好": "HẢO", "悪": "ÁC", "強": "CƯỜNG",
    "解": "GIẢI", "切": "THIẾT", "間": "GIAN", "空": "KHÔNG", "下": "HẠ",
    "上": "THƯỢNG", "合": "HỢP", "見": "KIẾN", "向": "HƯỚNG", "風": "PHONG",
    "請": "THỈNH", "社": "XÃ", "議": "NGHỊ", "室": "THẤT",
    # Frequently misread/missing common Joyo kanji in open-license sources
    "万": "VẠN", "財": "TÀI", "負": "PHỤ", "疲": "BÌ", "寄": "KÝ",
    "実": "THỰC", "例": "LỆ", "予": "DỰ", "隅": "NGUNG", "踊": "DŨNG",
    "賞": "THƯỞNG", "蔵": "TÀNG", "芸": "NGHỆ", "版": "BẢN", "泥": "NÊ",
    "捨": "XẢ", "庁": "SẢNH", "季": "QUÝ", "遍": "BIẾN", "躍": "DƯỢC",
    "貢": "CỐNG", "艇": "ĐĨNH", "舗": "PHỐ", "繊": "TIÊM", "縦": "TUNG",
    "糧": "LƯƠNG", "粘": "NIÊM", "痢": "LỊ", "犠": "HY", "滝": "LANG",
    "排": "BÀI", "庶": "THỨ", "巣": "SÀO", "巡": "TUẦN", "塁": "LŨY",
    "塀": "BÌNH", "圏": "KHUYÊN", "凹": "AO", "凸": "ĐỘT", "償": "THƯỜNG",
    "俵": "BIỂU", "但": "ĐÃN", "丈": "TRƯỢNG", "畑": "ĐIỀN", "栃": "LỆ",
    "埼": "KỲ", "込": "NHẬP",
    # Missing or wrong-first common Joyo kanji in neko_kanji / kanjidic_vn
    "山": "SƠN", "工": "CÔNG", "少": "THIỂU", "広": "QUẢNG", "主": "CHỦ",
    "写": "TẢ", "両": "LƯỠNG", "雪": "TUYẾT", "黄": "HOÀNG", "客": "KHÁCH",
    "要": "YẾU", "漢": "HÁN", "争": "TRANH", "注": "CHÚ", "庭": "ĐÌNH",
    "悲": "BI", "感": "CẢM", "格": "CÁCH", "単": "ĐƠN", "毒": "ĐỘC",
    "箱": "TƯƠNG", "堂": "ĐƯỜNG", "因": "NHÂN", "団": "ĐOÀN", "得": "ĐẮC",
    "資": "TƯ", "過": "QUÁ", "費": "PHÍ", "応": "ỨNG", "販": "PHIẾN",
    "与": "DỮ", "票": "PHIẾU", "巻": "QUYỂN", "占": "CHIẾM", "招": "CHIÊU",
    "訪": "PHỎNG", "巨": "CỰ", "庫": "KHỐ", "処": "XỬ", "乾": "CAN",
    "枕": "CHẨM", "貨": "HÓA", "迎": "NGHÊNH", "採": "THÁI", "丼": "ĐẢM",
    "射": "XẠ", "将": "TƯỚNG", "伎": "KỸ", "旬": "TUẦN", "尻": "CỪU",
    "発": "PHÁT", "画": "HỌA", "朝": "TRIỀU", "映": "ẢNH", "料": "LIỆU",
    "姉": "TỶ", "場": "TRƯỜNG", "台": "ĐÀI", "医": "Y", "住": "TRÚ",
    "頂": "ĐỈNH", "難": "NẠN", "降": "GIÁNG", "退": "THOÁI", "説": "THUYẾT",
    "記": "KÝ", "示": "THỊ", "相": "TƯƠNG", "盗": "ĐẠO", "治": "TRỊ",
    "機": "CƠ", "晩": "VÃN", "易": "DỊ", "断": "ĐOẠN", "政": "CHÍNH",
    "探": "THÁM", "払": "PHẤT", "戦": "CHIẾN", "怖": "BỐ", "当": "ĐƯƠNG",
    "幾": "KỶ", "差": "SAI", "容": "DUNG",
}

# Explicit fixes for known bad Vietnamese glosses/examples and rare Ateji from upstream data.
CURATED_ENTRY_FIXES: dict[str, dict[str, str]] = {
    "愛想": {
        "exampleVi_if_jp": "お愛想お願いします。",
        "exampleVi": "Làm ơn tính tiền giúp tôi.",
    },
    "マイナス": {
        "meaning": "âm; dấu trừ; trừ",
        "exampleVi_if_jp": "気温はマイナス6度です。",
        "exampleVi": "Nhiệt độ là âm 6 độ.",
    },
    "投入": {
        "meaning": "đầu tư; rót vào; ném vào; bỏ vào",
    },
    "所謂": {
        "meaning": "cái gọi là; cái được gọi là",
        "noteSuffix": "Ateji/thường viết いわゆる",
    },
    "饂飩": {
        "meaning": "mì udon (mì sợi to Nhật Bản)",
        "noteSuffix": "Ateji của うどん — thường viết bằng hiragana",
    },
    "蕎麦": {
        "meaning": "mì soba; kiều mạch",
        "noteSuffix": "Ateji của そば — thường viết bằng hiragana",
    },
    "煙草": {
        "meaning": "thuốc lá",
        "noteSuffix": "Ateji của たばこ — thường viết bằng hiragana/katakana",
    },
    "其処": {
        "meaning": "chỗ đó; ở đó",
        "noteSuffix": "Ateji của そこ — thường viết bằng hiragana",
    },
    "何処": {
        "meaning": "ở đâu; chỗ nào",
        "noteSuffix": "Ateji của どこ — thường viết bằng hiragana",
    },
    "彼処": {
        "meaning": "chỗ kia; ở kia",
        "noteSuffix": "Ateji của あそこ — thường viết bằng hiragana",
    },
    "何方": {
        "meaning": "bên nào; hướng nào; vị nào",
        "noteSuffix": "Ateji của どちら — thường viết bằng hiragana",
    },
    "迚も": {
        "meaning": "rất; vô cùng; không thể nào",
        "noteSuffix": "Ateji của とても — thường viết bằng hiragana",
    },
    "屹度": {
        "meaning": "chắc chắn; nhất định",
        "noteSuffix": "Ateji của きっと — thường viết bằng hiragana",
    },
    "兎に角": {
        "meaning": "dù sao đi nữa; trước hết",
        "noteSuffix": "Ateji của とにかく — thường viết bằng hiragana",
    },
    "態々": {
        "meaning": "cất công; cố tình; đặc biệt",
        "noteSuffix": "Ateji của わざわざ — thường viết bằng hiragana",
    },
    "態と": {
        "meaning": "cố ý; cố tình",
        "noteSuffix": "Ateji của わざと — thường viết bằng hiragana",
    },
    "流石": {
        "meaning": "quả đúng là; không hổ danh",
        "noteSuffix": "Ateji của さすが — thường viết bằng hiragana",
    },
    "殆ど": {
        "meaning": "hầu như; gần như",
        "noteSuffix": "thường viết bằng hiragana ほとんど",
    },
    "漸く": {
        "meaning": "cuối cùng thì; dần dần",
        "noteSuffix": "thường viết bằng hiragana ようやく",
    },
    "如何": {
        "meaning": "thế nào; ra sao",
        "noteSuffix": "thường viết bằng hiragana いかが",
    },
    "何故": {
        "meaning": "tại sao; vì sao",
        "noteSuffix": "thường viết bằng hiragana なぜ",
    },
    "何れ": {
        "meaning": "cái nào; không sớm thì muộn",
        "noteSuffix": "thường viết bằng hiragana いずれ",
    },
    "余り": {
        "meaning": "không mấy; quá mức; phần thừa",
        "noteSuffix": "khi là phó từ thường viết あまり/あんまり",
    },
    "丁度": {
        "meaning": "vừa đúng; vừa khít",
        "noteSuffix": "Ateji của ちょうど — thường viết bằng hiragana",
    },
    "醤油": {
        "meaning": "nước tương (xì dầu Nhật)",
        "noteSuffix": "thường viết しょうゆ",
    },
    "味噌": {
        "meaning": "tương đậu lên men miso",
        "noteSuffix": "thường viết みそ",
    },
    "胡椒": {
        "meaning": "hạt tiêu",
        "noteSuffix": "thường viết こしょう",
    },
    "可哀想": {
        "meaning": "tội nghiệp; đáng thương",
        "noteSuffix": "Ateji của かわいそう — thường viết bằng hiragana",
    },
    "素敵": {
        "meaning": "tuyệt vời; đẹp đẽ; duyên dáng",
        "noteSuffix": "Ateji của すてき — thường viết bằng hiragana",
    },
    "可愛": {
        "meaning": "dễ thương",
    },
    "可愛い": {
        "meaning": "dễ thương; xinh xắn",
        "noteSuffix": "Ateji của かわいい — thường viết bằng hiragana",
    },
    "即する": {
        "exampleJp": "現実に即した計画を立てる必要がある。",
        "exampleRomaji": "Genjitsu ni sokushita keikaku o tateru hitsuyou ga aru.",
        "exampleVi": "Cần lập ra một kế hoạch sát với thực tế.",
        "exampleVi_if_contains": "Đây là câu ví dụ",
    },
    "県庁": {
        "exampleVi_if_jp": "三重県の県庁所在地は津市です。",
        "exampleVi": "Trụ sở chính quyền tỉnh Mie đặt tại thành phố Tsu.",
    },
    "所在": {
        "exampleVi_if_jp": "三重県の県庁所在地は津市です。",
        "exampleVi": "Trụ sở chính quyền tỉnh Mie đặt tại thành phố Tsu.",
    },
    "みっともない": {
        "exampleVi_if_jp": "犬食いはみっともないよね。",
        "exampleVi": "Cúi sát mặt xuống bát khi ăn trông thật mất lịch sự nhỉ.",
    },
    "祭る": {
        "exampleVi_if_jp": "九頭竜明神を祭るために灯篭をながす。",
        "exampleVi": "Người ta thả đèn lồng để thờ cúng thần Kuzuryū Myōjin.",
    },
    "追及": {
        "exampleVi_if_jp": "会議で川添さんの追及を受けて、冷や汗ものだったよ。",
        "exampleVi": "Trong cuộc họp tôi bị anh Kawazoe truy vấn tới tấp, toát cả mồ hôi hột.",
    },
    "信者": {
        "exampleVi_if_jp": "ブードゥー教の信者ではありません。",
        "exampleVi": "Tôi không phải là tín đồ của đạo Voodoo.",
    },
}

# Clean-room replacement notes & Hán Việt fix for generic boilerplate N3 entries (preserves all 807 IDs).
CURATED_N3_FIXES: dict[str, dict[str, str]] = {
    "b23_03": {"note": "Hay dùng: ひじを打つ (đập khuỷu tay), ひじが痛い (đau khuỷu tay)."},
    "b23_06": {
        "hanviet": "CỪU",
        "note": "Hán Việt: CỪU · お尻 lịch sự hơn; hay dùng: お尻を打つ (ngã đập mông).",
    },
    "b23_07": {"note": "Hay dùng: ひざを曲げる (gập đầu gối), ひざが痛い (đau đầu gối)."},
    "b23_21": {"note": "Hay dùng: ストレスがたまる (tích tụ căng thẳng), ストレスを解消する (giải tỏa căng thẳng)."},
    "b23_29": {"note": "Hay dùng: めまいがする (bị hoa mắt chóng mặt)."},
    "b23_39": {"note": "Hay dùng: うがいをする (súc họng), うがい薬 (nước súc miệng)."},
    "b23_40": {"note": "Hay dùng: マスクをする／着ける (đeo khẩu trang), マスクを外す (tháo khẩu trang)."},
    "b23_41": {"note": "Hay dùng: ウイルスに感染する (nhiễm virus)."},
    "b23_42": {"note": "Hay dùng: ワクチンを打つ／接種する (tiêm vắc-xin)."},
    "b23_52": {"note": "Hay dùng: ダイエットをする (ăn kiêng), ダイエットに失敗する (giảm cân thất bại)."},
    "b24_06": {"note": "Hay dùng: 結果を聞いてほっとした (nghe kết quả mà thở phào nhẹ nhõm)."},
    "b24_08": {"note": "Diễn tả niềm háo hức mong đợi; hay dùng: 旅行が楽しみでわくわくする."},
    "b24_12": {"note": "Chỉ nỗi vất vả về thể chất lẫn tinh thần; khác với 苦しい (đau/nghẹt thở)."},
    "b24_17": {"note": "Hay dùng: 結果にがっかりする (thất vọng trước kết quả)."},
    "b24_18": {"note": "Hay dùng: 渋滞でいらいらする (bực bội vì kẹt xe)."},
    "b24_24": {"note": "Dùng cho tim đập nhanh vì hồi hộp hoặc rung động."},
    "b24_26": {"note": "Hay dùng: ～がうらやましい (ghen tị/ngưỡng mộ điều gì)."},
    "b24_27": {"note": "Chỉ cảm giác bồi hồi nhớ về kỷ niệm xưa."},
    "b25_31": {"note": "Từ Nhật chế (和製英語); hay dùng: カンニングをする (quay cóp khi thi)."},
    "b25_35": {"note": "Hay dùng: ホワイトボードに書く (viết lên bảng trắng)."},
    "b25_36": {"note": "Trong lớp học Nhật chỉ tờ tài liệu phát tay; hay dùng: プリントを配る (phát bài)."},
    "b25_39": {"note": "Thường dùng cho cuộc thi âm nhạc, nghệ thuật (音楽コンクール)."},
    "b25_40": {"note": "Hay dùng: スピーチコンテスト (cuộc thi hùng biện), コンテストに参加する."},
    "b25_47": {"note": "Từ ghép với クラス (lớp học); tương tự クラス (lớp)."},
    "b26_10": {"note": "Hay dùng: アドバイスをもらう (nhận lời khuyên), アドバイスをする (cho lời khuyên)."},
    "b26_36": {"note": "Viết tắt của ゼミナール; chỉ nhóm chuyên đề do giáo sư hướng dẫn ở đại học."},
    "b26_47": {"note": "Hay dùng: テーマを決める (chọn chủ đề), テーマに沿って話す (nói đúng chủ đề)."},
    "b27_03": {"note": "Hay dùng: ITエンジニア (kỹ sư CNTT), エンジニアとして働く."},
    "b27_13": {"note": "Thường chỉ người nội trợ làm bán thời gian; phân biệt với アルバイト (sinh viên làm thêm)."},
    "b27_32": {"note": "Từ đồng nghĩa thuần Nhật: 賞与 (thưởng định kỳ mùa hè/mùa đông)."},
    "b27_35": {"note": "Cuộc họp ngắn hoặc trao đổi nhanh; trang trọng hơn dùng 会議."},
    "b27_47": {"note": "Hay dùng: ビジネスマン (nhân viên kinh doanh), ビジネス会話 (giao tiếp công sở)."},
    "b27_49": {"note": "Hay dùng: オフィスビル (tòa nhà văn phòng), オフィスで働く."},
    "b27_50": {"note": "Chỉ toàn thể nhân viên vận hành một dự án hoặc cửa hàng."},
    "b28_01": {"note": "Hay dùng: ノートパソコンを開く (mở laptop), 持ち歩く (mang theo)."},
    "b28_02": {"note": "Hán Việt: HỌA DIỆN · Hay dùng: 画面を見る (nhìn màn hình), 画面を切り替える (chuyển màn hình)."},
    "b28_03": {"note": "Hay dùng: キーボードで入力する (nhập bằng bàn phím)."},
    "b28_04": {"note": "Cụm động từ với キー (phím) + 打つ (gõ)."},
    "b28_05": {"note": "Hay dùng: マウスを動かす (di chuột), マウスで選ぶ (chọn bằng chuột)."},
    "b28_06": {"note": "Hay dùng: プリンターで印刷する (in bằng máy in)."},
    "b28_07": {"note": "Hay dùng: ケーブルをつなぐ (cắm/nối dây cáp), 外す (rút cáp)."},
    "b28_08": {"note": "Hay dùng: ファイルを開く (mở tệp), ファイルを保存する (lưu tệp)."},
    "b28_09": {"note": "Hay dùng: フォルダを作る (tạo thư mục), フォルダに入れる (bỏ vào thư mục)."},
    "b28_10": {"note": "Hán Việt: ẤN LOÁT · 印刷する trang trọng hơn プリントする."},
    "b28_11": {"note": "Hay dùng: パスワードを入力する (nhập mật khẩu), パスワードを設定する (đặt mật khẩu)."},
    "b28_12": {"note": "Phân biệt tha động từ つなぐ (chủ động kết nối) và tự động từ つながる (đã kết nối)."},
    "b28_13": {"note": "Ở Nhật, ホームページ thường chỉ cả website nói chung."},
    "b28_14": {"note": "Hay dùng: サイトを見る (xem trang web), 公式サイト (trang web chính thức)."},
    "b28_15": {"note": "Hán Việt: KIỂM TÁC · Hay dùng: ネットで検索する (tìm kiếm trên mạng)."},
    "b28_16": {"note": "Hay dùng: ボタンをクリックする (nhấp nút), ダブルクリック (nhấp đúp)."},
    "b28_17": {"note": "Đối nghĩa với ハード〔ウェア〕 (phần cứng); hay dùng: ソフトを入れる (cài phần mềm)."},
    "b28_18": {"note": "Đối nghĩa với アップロードする (tải lên)."},
    "b28_19": {"note": "Hay dùng: ブログを更新する (cập nhật blog)."},
    "b28_20": {"note": "Trong đời sống thường dùng nhất là メール (cũng chỉ tin nhắn điện thoại)."},
    "b28_21": {"note": "Trong giao tiếp hay nói tắt thành アドレス hoặc メアド."},
    "b28_22": {"note": "Hán Việt: TẢ CHÂN THIÊM PHÓ · Danh từ đi kèm: 添付ファイル (tệp đính kèm)."},
    "b28_23": {"note": "Hay dùng: ウイルスに感染する (nhiễm virus), ウイルス対策 (phòng chống mã độc)."},
    "b28_24": {"note": "Hán Việt: BẢO TỒN · Hay dùng: データを保存する (lưu dữ liệu), 上書き保存 (lưu ghi đè)."},
    "b28_25": {"note": "Hán Việt: TƯỚC TRỪ · Hay dùng: データを削除する (xóa dữ liệu)."},
    "b28_26": {"note": "Hán Việt: NHẬP LỰC · Hay dùng: 個人情報を入力する (nhập thông tin cá nhân)."},
    "b28_27": {"note": "受信する trang trọng/kỹ thuật hơn 受け取る."},
    "b28_28": {"note": "送信する trang trọng hơn 送る; đối nghĩa với 受信する (nhận)."},
    "b28_29": {"note": "Chú ý trợ từ に: ～に返信する (trả lời ai/thư nào)."},
    "b28_30": {"note": "Hán Việt: CHUYỂN TỐNG · Hay dùng: 他の人にメールを転送する."},
    "b29_18": {"note": "Hay dùng: 強いライバル (đối thủ mạnh), ライバルに勝つ (thắng đối thủ)."},
    "b29_26": {"note": "Hay dùng: チームのメンバー (thành viên trong đội), メンバーに入る (gia nhập)."},
    "b29_29": {"note": "Hay dùng: チームのリーダー (trưởng nhóm), リーダーを務める (giữ vai trò lãnh đạo)."},
    "b30_02": {"note": "Dùng cho cả ngoại hình, phong cách lẫn hành động ấn tượng; dạng biến đổi: かっこよくなる."},
    "b30_04": {"note": "Hay dùng để khen vóc dáng cân đối; trái nghĩa: スタイルが悪い."},
    "b30_05": {"note": "Ở Nhật thường chỉ dáng người mảnh mai hoặc cách xử lý gọn gàng."},
    "b30_07": {"note": "Dùng cho cả người (eat/dress well) lẫn quán xá/đồ vật hợp gu."},
    "b30_19": {"note": "Dùng được cho cả nội dung thú vị lẫn người có tính cách hài hước."},
    "b30_20": {"note": "Thường đi với người hay tình cách: のんきな人 (người vô tư)."},
    "b30_21": {"note": "Thường mang sắc thái chê nhẹ; có thể nói けちをする (ky bo)."},
    "b30_22": {"note": "Hay dùng: わがままを言う (đòi hỏi ích kỷ/làm nũng)."},
    "b30_44": {"note": "Hay dùng: 好みのタイプ (mẫu người thích), こういうタイプ (kiểu người này)."},
    "b30_48": {"note": "Đồng nghĩa nhẹ hơn với ユーモラスな; trái nghĩa: ユーモアがない."},
    "b34_01": {"note": "Tượng thanh tiếng mưa rơi xối xả; hay dùng: 雨がざあざあ降る."},
    "b34_02": {"note": "Tả mưa rơi thưa hạt hoặc lật trang sách từng tờ."},
    "b34_03": {"note": "Tả không khí trò chuyện đông vui rôm rả: わいわい話す／騒ぐ."},
    "b34_04": {"note": "Tả trạng thái mỉm cười liên tục; hay dùng: にこにこ笑う."},
    "b34_05": {"note": "Khác にこにこ (kéo dài), にっこり tả một lần nhoẻn cười tươi."},
    "b34_06": {"note": "Hay dùng: じっと見る (nhìn chăm chú), じっと待つ (chờ yên lặng)."},
    "b34_07": {"note": "Mang sắc thái không lịch sự; hay dùng: 人をじろじろ見る."},
    "b34_08": {"note": "Hay dùng: ぶつぶつ文句を言う (lầm bầm phàn nàn)."},
    "b34_09": {"note": "Hay dùng: ひそひそ話す (nói chuyện thì thầm)."},
    "b34_10": {"note": "Hay dùng: 日本語がぺらぺらだ (nói tiếng Nhật lưu loát)."},
    "b34_11": {"note": "Hay dùng: おなかがぺこぺこだ (đói meo bụng)."},
    "b34_12": {"note": "Tượng thanh uống nước liên tục: 水をごくごく飲む."},
    "b34_13": {"note": "Hay dùng: はっきり言う (nói rõ ràng), はっきり見える (nhìn rõ)."},
    "b34_14": {"note": "Chỉ sự thay đổi trọn vẹn: すっかり忘れる (quên sạch), すっかり治る (khỏi hẳn)."},
    "b34_15": {"note": "Hay dùng: しっかり勉強する (học hành nghiêm túc), しっかり握る (nắm chặt)."},
    "b34_16": {"note": "Hay dùng: きちんと片づける (dọn dẹp gọn gàng), きちんと守る (tuân thủ nghiêm chỉnh)."},
    "b34_17": {"note": "Khẩu ngữ hơn きちんと; hay dùng: ちゃんと食べる (ăn uống đàng hoàng)."},
    "b34_18": {"note": "Hay dùng: うっかり忘れる (lỡ quên mất), うっかり間違える (sơ ý nhầm)."},
    "b34_19": {"note": "Thường đi với mẫu biến đổi なる/増える: ますます暑くなる (càng lúc càng nóng)."},
    "b34_20": {"note": "Chỉ biến đổi từ từ theo thời gian: だんだん暖かくなる."},
    "b34_21": {"note": "Tốc độ nhanh hơn だんだん; hay dùng: 仕事がどんどん進む (việc trôi nhanh)."},
    "b35_04": {"note": "Biểu lộ thái độ phật ý đột ngột, thường giữ trong lòng."},
    "b35_05": {"note": "Hay dùng: ～にうんざりする (chán ngán điều gì lặp đi lặp lại)."},
    "b35_06": {"note": "Cũng dùng để tả cảm giác khó chịu, sôi máu vì bực tức."},
    "b35_09": {"note": "Tả tinh thần/cơ thể nhẹ nhõm sau khi ngủ, tắm hoặc giải quyết xong việc."},
    "b35_10": {"note": "Hay dùng: 休日に家でのんびりする (nghỉ ngơi thư thái ở nhà ngày lễ)."},
    "b35_11": {"note": "Hay dùng: ぴかぴかに磨く (đánh bóng loáng), ぴかぴかの一年生 (học sinh mới tinh)."},
    "b35_13": {"note": "Hay dùng: 机の上がごちゃごちゃしている (mặt bàn bừa bộn)."},
    "b35_14": {"note": "Tả đồ vật rách tả tơi hoặc cơ thể rã rời sau vận động mạnh."},
    "b35_15": {"note": "Hay dùng: ばらばらになる (rời ra từng mảnh / tan rã mỗi người một ngả)."},
    "b35_16": {"note": "Hay dùng: サイズがぴったり (vừa khít cỡ), 予定にぴったり (đúng sát lịch)."},
    "b35_17": {"note": "Hay dùng: 雨でびしょびしょになる (ướt sũng vì mưa)."},
    "b35_18": {"note": "Hay dùng: 時間がある／たっぷり使う (dành dư dả thời gian), 栄養たっぷり."},
    "b35_19": {"note": "Hay dùng: そっと置く (đặt khẽ), そっとドアを閉める (khép cửa nhẹ)."},
    "b35_20": {"note": "Thường dùng thúc giục hành động: さっさと片づける (dọn nhanh lên)."},
    "b35_21": {"note": "Hay dùng: ざっと目を通す (đọc lướt qua sơ bộ)."},
    "b35_22": {"note": "Trái nghĩa với ざっと; hay dùng: じっくり考える (suy nghĩ thật kỹ)."},
    "b35_23": {"note": "Hầu như chỉ đi với 寝る/眠る: ぐっすり眠る (ngủ một giấc sâu)."},
    "b35_24": {"note": "Hay dùng: 時間にぎりぎり間に合う (vừa kịp giờ sát nút)."},
    "b35_25": {"note": "Dùng cho người/vật giống hệt nhau: 父にそっくりだ (giống bố y đúc)."},
    "b37_01": {"note": "Động từ ghép 追う (đuổi) + 付く (bám tới) -> 追いつく (bắt kịp)."},
    "b37_02": {"note": "Động từ ghép 歩く (đi) + 回る (vòng quanh) -> 歩き回る (đi lại khắp nơi)."},
    "b37_03": {"note": "Động từ ghép 引く (kéo) + 受ける (nhận) -> 引き受ける (nhận đảm trách)."},
}

MOJIBAKE_RE = re.compile(r"[a-zà-ỹA-ZÀ-Ỹ]\?[a-zà-ỹA-ZÀ-Ỹ]|\?\?|\ufffd")

# Curated unambiguous common Japanese readings for segments missing ruby in Tatoeba/neko furigana.
CURATED_READINGS: dict[str, str] = {
    "私": "わたし", "僕": "ぼく", "俺": "おれ", "彼": "かれ", "彼女": "かのじょ",
    "君": "きみ", "誰": "だれ", "何": "なに", "人": "ひと", "方": "かた",
    "者": "もの", "物": "もの", "事": "こと", "所": "ところ", "的": "てき",
    "一": "いち", "二": "に", "三": "さん", "四": "よん", "五": "ご",
    "六": "ろく", "七": "なな", "八": "はち", "九": "きゅう", "十": "じゅう",
    "百": "ひゃく", "千": "せん", "万": "まん", "円": "えん",
    "日": "ひ", "月": "つき", "年": "とし", "時": "じ", "分": "ふん",
    "秒": "びょう", "度": "ど", "回": "かい", "個": "こ", "番": "ばん",
    "中": "なか", "上": "うえ", "下": "した", "前": "まえ", "後": "あと",
    "右": "みぎ", "左": "ひだり", "外": "そと", "内": "うち", "間": "あいだ",
    "今": "いま", "今日": "きょう", "明日": "あした", "昨日": "きのう",
    "今朝": "けさ", "今年": "ことし", "毎日": "まいにち", "毎年": "まいとし",
    "毎月": "まいつき", "毎週": "まいしゅう", "今週": "こんしゅう", "来週": "らいしゅう",
    "先週": "せんしゅう", "来年": "らいねん", "去年": "きょねん", "本日": "ほんじつ",
    "平日": "へいじつ", "休日": "きゅうじつ", "祝日": "しゅくじつ", "誕生日": "たんじょうび",
    "月曜日": "げつようび", "火曜日": "かようび", "水曜日": "すいようび",
    "木曜日": "もくようび", "金曜日": "きんようび", "土曜日": "どようび",
    "日曜日": "にちようび", "何曜日": "なんようび",
    "一日": "いちにち", "二日": "ふつか", "三日": "みっか", "四日": "よっか",
    "五日": "いつか", "六日": "むいか", "七日": "なのか", "八日": "ようか",
    "九日": "ここのか", "十日": "とおか", "二十日": "はつか",
    "一月": "いちがつ", "二月": "にがつ", "三月": "さんがつ", "四月": "しがつ",
    "五月": "ごがつ", "六月": "ろくがつ", "七月": "しちがつ", "八月": "はちがつ",
    "九月": "くがつ", "十月": "じゅうがつ", "十一月": "じゅういちがつ", "十二月": "じゅうにがつ",
    "時間": "じかん", "日本": "にほん", "日本語": "にほんご",
    "英語": "えいご", "家": "いえ", "本": "ほん", "車": "くるま", "水": "みず",
    "火": "ひ", "木": "き", "金": "かね", "土": "つち", "雨": "あめ",
    "雪": "ゆき", "風": "かぜ", "空": "そら", "山": "やま", "川": "かわ",
    "海": "うみ", "花": "はな", "犬": "いぬ", "猫": "ねこ", "目": "め",
    "耳": "みみ", "口": "くち", "手": "て", "足": "あし", "顔": "かお",
    "頭": "あたま", "心": "こころ", "気": "き", "力": "ちから", "声": "こえ",
    "国": "くに", "町": "まち", "店": "みせ", "道": "みち", "駅": "えき",
    "男": "おとこ", "女": "おんな", "子": "こ", "親": "おや", "母": "はは",
    "父": "ちち", "兄": "あに", "姉": "あね", "弟": "おとうと", "妹": "いもうと",
    "見": "み", "行っ": "いっ", "行き": "いき", "行く": "いく", "行か": "いか",
    "来": "き", "来る": "くる", "来い": "こい", "出": "で", "出る": "でる",
    "出し": "だし", "出す": "だす", "入っ": "はいっ", "入る": "はいる",
    "入れ": "いれ", "言っ": "いっ", "言わ": "いわ", "言い": "いい", "言え": "いえ",
    "化": "か", "官": "かん", "屋": "や", "犯": "はん", "院": "いん",
    "系": "けい", "戦": "せん", "率": "りつ", "長": "ちょう", "製": "せい",
    "産": "さん", "費": "ひ", "力": "りょく", "業": "ぎょう", "式": "しき",
    "新宿": "しんじゅく", "渋谷": "しぶや", "大阪": "おおさか", "東京": "とうきょう",
    "京都": "きょうと", "太郎": "たろう", "花子": "はなこ", "一郎": "いちろう",
    "加藤": "かとう", "佐藤": "さとう", "鈴木": "すずき", "田中": "たなか",
    "高橋": "たかはし", "山田": "やまだ", "吉田": "よしだ", "伊藤": "いとう",
    "渡辺": "わたなべ", "中村": "なかむら", "小林": "こばやし", "斎藤": "さいとう",
    "山本": "やまもと", "松本": "まつもと", "井上": "いのうえ", "木村": "きむら",
    "林": "はやし", "清水": "しみず", "山崎": "やまざき", "池田": "いけだ",
    "暑": "あつ", "寒": "さむ", "高": "たか", "安": "やす", "新": "あたら",
    "古": "ふる", "早": "はや", "遅": "おそ", "良": "よ", "悪": "わる",
    "多": "おお", "少": "すく", "近": "ちか", "遠": "とお", "広": "ひろ",
    "狭": "せま", "強": "つよ", "弱": "よわ", "重": "おも", "軽": "かる",
    "好き": "すき", "古い": "ふるい", "新しい": "あたらしい", "大きい": "おおきい",
    "小さい": "ちいさい", "高い": "たかい", "安い": "やすい", "多い": "おおい",
    "少ない": "すくない", "良い": "いい", "悪い": "わるい", "長い": "ながい",
    "短い": "みじかい", "早い": "はやい", "遅い": "おそい", "暑い": "あつい",
    "寒い": "さむい", "近い": "ちかい", "遠い": "とおい", "強い": "つよい",
    "弱い": "よわい", "重い": "おもい", "軽い": "かるい", "広い": "ひろい",
    "狭い": "せまい", "白い": "しろい", "黒い": "くろい", "赤い": "あかい",
    "青い": "あおい", "怖い": "こわい", "眠い": "ねむい", "痛い": "いたい",
    "甘い": "あまい", "辛い": "からい", "暖かい": "あたたかい",
    "冷たい": "つめたい", "涼しい": "すずしい", "若い": "わかい", "明るい": "あかるい",
    "暗い": "くらい", "眠れ": "ねむれ", "開い": "あい", "開け": "あけ",
    "閉め": "しめ", "閉じ": "とじ", "離れ": "はなれ", "変え": "かえ",
    "建て": "たて", "立て": "たて", "止め": "とめ", "終え": "おえ",
    "超え": "こえ", "忘れ": "わすれ", "見せ": "みせ", "教え": "おしえ",
    "調べ": "しらべ", "食べ": "たべ", "考え": "かんがえ", "続け": "つづけ",
    "始め": "はじめ", "疲れ": "つかれ", "晴れ": "はれ", "慣れ": "なれ",
    "生ま": "うま", "生まれ": "うまれ", "決め": "きめ", "認め": "みとめ",
    "集め": "あつめ", "求め": "もとめ", "進め": "すすめ", "比べ": "くらべ",
    "育て": "そだて", "捨て": "すて", "答え": "こたえ", "迎え": "むかえ",
    "抱え": "かかえ", "支え": "ささえ", "伝え": "つたえ", "覚え": "おぼえ",
    "聞こえ": "きこえ", "見え": "みえ", "増え": "ふえ", "消え": "きえ",
    "燃え": "もえ", "濡れ": "ぬれ", "汚れ": "よごれ", "倒れ": "たおれ",
    "割れ": "われ", "折れ": "おれ", "流れ": "ながれ", "遅れ": "おくれ",
    "壊れ": "こわれ", "連れ": "つれ", "切れ": "きれ", "負け": "まけ",
    "受け": "うけ", "付け": "つけ", "続け": "つづけ", "助け": "たすけ",
    "届け": "とどけ", "掛け": "かけ", "避け": "さけ", "抜け": "ぬけ",
    "上げ": "あげ", "下げ": "さげ", "逃げ": "にげ", "挙げ": "あげ",
    "稼": "かせ", "遊": "あそ", "選": "えら", "弾": "ひ", "拭": "ふ",
    "破": "やぶ", "渡": "わた", "届": "とど", "残": "のこ", "守": "まも",
    "祈": "いの", "怒": "おこ", "笑": "わら", "泣": "な", "歌": "うた",
    "踊": "おど", "泳": "およ", "走": "はし", "歩": "ある", "登": "のぼ",
    "降": "お", "乗": "の", "寝": "ね", "起": "お", "働": "はたら",
    "休": "やす", "遊ん": "あそん", "飲ん": "のん", "読ん": "よん",
    "選ん": "えらん", "死ん": "しん", "呼ん": "よん", "住ん": "すん",
    "飛ん": "とん", "並ん": "ならん", "込ん": "こん", "頼ん": "たのん",
    "噛ん": "かん", "包ん": "つつん", "進ん": "すすん", "盗ん": "ぬすん",
    "望ん": "のぞん", "楽しん": "たのしん", "悲しん": "かなしん",
    "歩い": "あるい", "急い": "いそい", "弾い": "ひい", "拭い": "ふい",
    "書い": "かい", "聞い": "きい", "働い": "はたらい", "泳い": "およい",
    "脱い": "ぬい", "置い": "おい", "咲い": "さい", "開い": "あい",
    "付い": "つい", "着い": "つい", "吹い": "ふい", "続い": "つづい",
    "気づい": "きづい", "抱い": "だい", "描い": "えがい", "向い": "むい",
    "焼い": "やい", "引い": "ひい", "磨い": "みがい", "防い": "ふせい",
    "招い": "まねい", "騒い": "さわい", "渇い": "かわい", "乾い": "かわい",
    "取っ": "とっ", "作っ": "つくっ", "降っ": "ふっ", "払っ": "はらっ",
    "通っ": "かよっ", "勝っ": "かっ", "立っ": "たっ", "破っ": "やぶっ",
    "持っ": "もっ", "待っ": "まっ", "買っ": "かっ", "使っ": "つかっ",
    "思っ": "おもっ", "知っ": "しっ", "切っ": "きっ", "売っ": "うっ",
    "戻っ": "もどっ", "帰っ": "かえっ", "入っ": "はいっ", "終わっ": "おわっ",
    "始まっ": "はじまっ", "乗っ": "のっ", "残っ": "のこっ", "走っ": "はしっ",
    "座っ": "すわっ", "笑っ": "わらっ", "歌っ": "うたっ", "洗っ": "あらっ",
    "会っ": "あっ", "合っ": "あっ", "違っ": "ちがっ", "戦っ": "たたかっ",
    "怒っ": "おこっ", "祈っ": "いのっ", "送っ": "おくっ", "贈っ": "おくっ",
    "困っ": "こまっ", "登っ": "のぼっ", "渡っ": "わたっ", "守っ": "まもっ",
    "拾っ": "ひろっ", "測っ": "はかっ", "量っ": "はかっ",
    "習っ": "ならっ", "手伝っ": "てつだっ", "従っ": "したがっ", "向かっ": "むかっ",
    "誘っ": "さそっ", "飾っ": "かざっ", "掛かっ": "かかっ", "鳴っ": "なっ",
    "集まっ": "あつまっ", "決まっ": "きまっ", "見つかっ": "みつかっ",
    "建っ": "たっ", "経っ": "たっ", "打っ": "うっ", "撃っ": "うっ",
    "映っ": "うつっ", "写っ": "うつっ", "移っ": "うつっ", "撮っ": "とっ",
    "触っ": "さわっ", "閉まっ": "しまっ", "失っ": "うしなっ", "構っ": "かまっ",
    "頼っ": "たよっ", "吸っ": "すっ", "振っ": "ふっ", "張っ": "はっ",
    "断っ": "ことわっ", "計っ": "はかっ", "踊っ": "おどっ", "眠っ": "ねむっ",
    "釣っ": "つっ", "配っ": "くばっ", "黙っ": "だまっ", "湿っ": "しめっ",
    "奪っ": "うばっ", "伺っ": "うかがっ", "扱っ": "あつかっ", "争っ": "あらそっ",
    "救っ": "すくっ", "補っ": "おぎなっ", "嫌っ": "きらっ", "疑っ": "うたがっ",
    "祝っ": "いわっ", "願っ": "ねがっ", "言っ": "いっ",
    "話し": "はなし", "返し": "かえし", "直し": "なおし", "出し": "だし",
    "押し": "おし", "消し": "けし", "渡し": "わたし", "探し": "さがし",
    "貸し": "かし", "落とし": "おとし", "殺し": "ころし",
    "壊し": "こわし", "残し": "のこし", "起こし": "おこし", "移し": "うつし",
    "映し": "うつし", "示し": "しめし", "試し": "ためし", "許し": "ゆるし",
    "目指し": "めざし", "過ごし": "すごし", "減らし": "へらし", "増やし": "ふやし",
    "治し": "なおし", "燃やし": "もやし", "濡らし": "ぬらし", "冷やし": "ひやし",
    "鳴らし": "ならし", "隠し": "かくし", "見直し": "みなおし", "取り戻し": "とりもどし",
    "作ら": "つくら", "行か": "いか", "書か": "かか", "聞か": "きか",
    "読ま": "よま", "飲ま": "のま", "話さ": "はなさ", "持た": "もた",
    "待た": "また", "買わ": "かわ", "使わ": "つかわ", "思わ": "おもわ",
    "知ら": "しら", "切ら": "きら", "売ら": "うら", "帰ら": "かえら",
    "入ら": "はいら", "乗ら": "のら", "残ら": "のこら", "走ら": "はしら",
    "笑わ": "わらわ", "歌わ": "うたわ", "洗わ": "あらわ", "会わ": "あわ",
    "違わ": "ちがわ", "怒ら": "おこら", "困ら": "こまら", "渡ら": "わたら",
    "守ら": "まもら", "払わ": "はらわ", "習わ": "ならわ", "勝た": "かた",
    "立た": "たた", "届か": "とどか", "届き": "とどき", "働き": "はたらき",
    "歩き": "あるき", "聞き": "きき", "書き": "かき", "弾き": "ひき",
    "脱ぎ": "ぬぎ", "泳ぎ": "およぎ", "急ぎ": "いそぎ", "洗い": "あらい",
    "買い": "かい", "使い": "つかい", "会い": "あい", "笑い": "わらい",
    "歌い": "うたい", "戦い": "たたかい", "払い": "はらい", "習い": "ならい",
    "思い": "おもい", "違い": "ちがい", "願い": "ねがい", "伺い": "うかがい",
    "助け": "たすけ", "付け": "つけ", "向け": "むけ",
    "読み": "よみ", "飲み": "のみ", "休み": "やすみ", "進み": "すすみ",
    "住み": "すみ", "楽しみ": "たのしみ", "悲しみ": "かなしみ", "込み": "こみ",
    "高く": "たかく", "安く": "やすく", "寒く": "さむく", "暑く": "あつく",
    "長く": "ながく", "短く": "みじかく", "早く": "はやく", "遅く": "おそく",
    "強く": "つよく", "弱く": "よわく", "広く": "ひろく", "狭く": "せまく",
    "大きく": "おおきく", "小さく": "ちいさく", "新しく": "あたらしく",
    "古く": "ふるく", "多く": "おおく", "少なく": "すくなく", "良く": "よく",
    "悪く": "わるく", "近く": "ちかく", "遠く": "とおく", "軽く": "かるく",
    "重く": "おもく", "白く": "しろく", "黒く": "くろく", "赤く": "あかく",
    "青く": "あおく", "難しく": "むずかしく", "易しく": "やさしく",
    "楽しく": "たのしく", "嬉しく": "うれしく", "悲しく": "かなしく",
    "美しく": "うつくしく", "暖かく": "あたたかく", "冷たく": "つめたく",
    "涼しく": "すずしく", "明るく": "あかるく", "暗く": "くらく",
    "怖く": "こわく", "眠く": "ねむく", "痛く": "いたく", "甘く": "あまく",
    "辛く": "からく", "若く": "わかく", "忙しく": "いそがしく", "優しく": "やさしく",
    "厳しく": "きびしく", "詳しく": "くわしく", "激しく": "はげしく", "珍しく": "めずらしく",
    "等しく": "ひとしく", "正しく": "ただしく", "寂しく": "さびしく", "怪しく": "あやしく",
    "懐かしく": "なつかしく", "悔しく": "くやしく", "恥ずかしく": "はずかしく",
    "め": "め", "高っ": "たかっ", "安っ": "やすっ", "良っ": "よっ",
    "誰か": "だれか", "何か": "なにか", "何も": "なにも", "誰も": "だれも",
    "一日": "いちにち", "二人": "ふたり", "一人": "ひとり", "三人": "さんにん",
    "四日": "よっか", "二日": "ふつか", "三日": "みっか", "十日": "とおか",
    "二十歳": "はたち", "今年": "ことし", "来年": "らいねん", "去年": "きょねん",
    "毎週": "まいしゅう", "今週": "こんしゅう", "来週": "らいしゅう", "先週": "せんしゅう",
    "今月": "こんげつ", "来月": "らいげつ", "先月": "せんげつ",
    # Additional curated readings to guarantee 100% exampleRomaji coverage (7,115/7,115)
    "行こう": "いこう", "二、三": "に、さん", "四、五": "よん、ご",
    "遠かっ": "とおかっ", "飼い": "かい", "祇園": "ぎおん",
    "言える": "いえる", "２千": "にせん", "７千": "ななせん",
    "暗し": "くらし", "算用": "さんよう", "津": "つ", "吉野": "よしの",
    "濡れ衣": "ぬれぎぬ", "須恵": "すえ", "撮ろう": "とろう",
    "降ろう": "ふろう", "犬食い": "いぬぐい", "沙汰": "さた",
    "婆": "ばあ", "艇": "てい", "鞘": "さや", "師": "し", "如く": "ごとく",
    "遠々": "とおどお", "存": "ぞん", "寒かっ": "さむかっ",
    "豊臣": "とよとみ", "天保": "てんぽう", "明神": "みょうじん",
    "美徳": "びとく", "止めろ": "やめろ", "惠介": "けいすけ",
    "馳走": "ちそう", "久秀": "ひさひで", "長けれ": "ながけれ",
    "木立": "こだち", "穣": "じょう", "衛門": "えもん", "光嘉": "みつよし",
    "大久保": "おおくぼ", "吟": "ぎん", "坊": "ぼう", "縮緬": "ちりめん",
    "聲明": "しょうみょう", "月ヶ瀬": "つきがせ", "跆拳": "てこん",
    "然": "なり", "祓う": "はらう", "当別": "とうべつ", "就こう": "つこう",
    "神奈川": "かながわ", "永平寺": "えいへいじ", "昭乗": "しょうじょう",
    "若狭": "わかさ", "淀江": "よどえ", "空き間": "あきま",
    "元就": "もとなり", "隆房": "たかふさ", "調": "ちょう",
    "実盛": "さねもり", "日吉": "ひよし", "茂次郎": "しげじろう",
    "会津": "あいづ", "文永": "ぶんえい", "従い": "したがい",
    "家康": "いえやす", "西郷": "さいごう", "郷": "きょう",
    "延暦": "えんりゃく", "行き詰まっ": "いきづまっ", "蹴鞠": "けまり",
    "帖": "じょう", "敗": "はい", "義教": "よしのり", "伏見": "ふしみ",
    "地平": "ちへい", "頼朝": "よりとも", "読経": "どきょう",
    "曽根崎": "そねざき", "宗矩": "むねのり", "秀忠": "ひでただ",
    "川添": "かわぞえ", "失い": "うしない", "枩蔵": "まつぞう",
    "襁褓": "むつ", "荘重": "そうちょう", "鉱造": "こうぞう",
    "志賀": "しが", "高槻": "たかつき", "縫": "ぬ", "教": "きょう",
    "強かっ": "つよかっ", "静": "しずか", "保元": "ほうげん",
    "恵子": "けいこ", "言えよ": "いえよ", "支": "し", "宗盛": "むねもり",
    "義満": "よしみつ", "永楽": "えいらく", "孝徳": "こうとく",
    "深草": "ふかくさ", "接": "つ", "平手": "ひらて", "平治": "へいじ",
    "弥十郎": "やじゅうろう", "治兵衛": "じへえ", "徳川": "とくがわ",
}

_ROMAJI_DIGRAPHS = {
    "きゃ": "kya", "きゅ": "kyu", "きょ": "kyo",
    "しゃ": "sha", "しゅ": "shu", "しょ": "sho",
    "ちゃ": "cha", "ちゅ": "chu", "ちょ": "cho",
    "にゃ": "nya", "にゅ": "nyu", "にょ": "nyo",
    "ひゃ": "hya", "ひゅ": "hyu", "ひょ": "hyo",
    "みゃ": "mya", "みゅ": "myu", "みょ": "myo",
    "りゃ": "rya", "りゅ": "ryu", "りょ": "ryo",
    "ぎゃ": "gya", "ぎゅ": "gyu", "ぎょ": "gyo",
    "じゃ": "ja",  "じゅ": "ju",  "じょ": "jo",
    "びゃ": "bya", "びゅ": "byu", "びょ": "byo",
    "ぴゃ": "pya", "ぴゅ": "pyu", "ぴょ": "pyo",
    "ぢゃ": "ja",  "ぢゅ": "ju",  "ぢょ": "jo",
    "ふぁ": "fa",  "ふぃ": "fi",  "ふぇ": "fe",  "ふぉ": "fo",
    "てぃ": "ti",  "でぃ": "di",  "とぅ": "tu",  "どぅ": "du",
    "うぃ": "wi",  "うぇ": "we",  "うぉ": "wo",
    "しぇ": "she", "ちぇ": "che", "じぇ": "je",
    "ヴぁ": "va",  "ヴぃ": "vi",  "ヴぇ": "ve",  "ヴぉ": "vo",
}

_ROMAJI_MONO = {
    "あ": "a", "い": "i", "う": "u", "え": "e", "お": "o",
    "か": "ka", "き": "ki", "く": "ku", "け": "ke", "こ": "ko",
    "さ": "sa", "し": "shi", "す": "su", "せ": "se", "そ": "so",
    "た": "ta", "ち": "chi", "つ": "tsu", "て": "te", "と": "to",
    "な": "na", "に": "ni", "ぬ": "nu", "ね": "ne", "の": "no",
    "は": "ha", "ひ": "hi", "ふ": "fu", "へ": "he", "ほ": "ho",
    "ま": "ma", "み": "mi", "む": "mu", "め": "me", "も": "mo",
    "や": "ya", "ゆ": "yu", "よ": "yo",
    "ら": "ra", "り": "ri", "る": "ru", "れ": "re", "ろ": "ro",
    "わ": "wa", "ゐ": "wi", "ゑ": "we", "を": "o", "ん": "n",
    "が": "ga", "ぎ": "gi", "ぐ": "gu", "げ": "ge", "ご": "go",
    "ざ": "za", "じ": "ji", "ず": "zu", "ぜ": "ze", "ぞ": "zo",
    "だ": "da", "ぢ": "ji", "づ": "zu", "で": "de", "ど": "do",
    "ば": "ba", "び": "bi", "ぶ": "bu", "べ": "be", "ぼ": "bo",
    "ぱ": "pa", "ぴ": "pi", "ぷ": "pu", "ぺ": "pe", "ぽ": "po",
    "ゔ": "vu",
    "ぁ": "a", "ぃ": "i", "ぅ": "u", "ぇ": "e", "ぉ": "o",
    "ゃ": "ya", "ゅ": "yu", "ょ": "yo",
}

# Ordered thematic categories: (key, display_title, vi_regex, en_regex)
# Matched in priority order against Vietnamese meaning & English glosses!
THEME_RULES: list[tuple[str, str, re.Pattern[str], re.Pattern[str]]] = [
    ("greetings", "Chào hỏi & Giao tiếp",
     re.compile(r"(?<![\w\u00C0-\u024F\u1E00-\u1EFF])(xin chào|chào|cảm ơn|cám ơn|xin lỗi|tạm biệt|vâng|dạ vâng|dạ thưa|tôi|chúng tôi|chúng ta|bạn|anh ấy|cô ấy|tớ|ngài|quý vị|chúc mừng|xin mời|làm ơn|không có gì|được rồi|hẹn gặp|rất vui)(?![\w\u00C0-\u024F\u1E00-\u1EFF])", re.I),
     re.compile(r"\b(hello|goodbye|bye|thanks?|thank you|sorry|excuse me|please|welcome|greeting|pardon|yes|no|yeah|nope|uh-huh)\b", re.I)),
    ("numbers", "Số đếm & Lượng từ",
     re.compile(r"\b(số đếm|chữ số|lượng từ|đơn vị|phần trăm|tỷ lệ|tỉ lệ|nghìn|triệu|trăm|vạn|tá|chục|gấp|hạng|thứ tự|chiếc|cuốn|km|mét|centimet|gam|gram|kilogam|lít|yên|đô la|euro|rưỡi|một nửa)\b|^(một|hai|ba|bốn|năm|sáu|bảy|tám|chín|mười|không)$", re.I),
     re.compile(r"^(zero|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|twenty|thirty|forty|fifty|hundred|thousand|million|billion)$|\b(digit|percent|percentage|ratio|decimal|fraction|meter|gram|liter|yen|dozen|quantity|amount)\b", re.I)),
    ("time", "Thời gian, Ngày & Mùa",
     re.compile(r"\b(thời gian|giờ|phút|giây|ngày|tuần|tháng|năm|thế kỷ|mùa|xuân|hạ|hè|thu|đông|sáng|trưa|chiều|tối|đêm|khuya|hôm nay|hôm qua|ngày mai|ngày kia|tuần sau|tuần trước|năm nay|năm sau|năm ngoái|cuối tuần|lịch|kỳ nghỉ|tương lai|quá khứ|hiện tại|thời đại|lúc|khi|sớm|muộn|trễ|đúng giờ|tạm thời|định kỳ|vĩnh viễn|dịp|hạn)\b", re.I),
     re.compile(r"\b(time|hour|minute|second|day|week|month|year|century|decade|season|spring|summer|autumn|fall|winter|morning|noon|afternoon|evening|night|midnight|today|yesterday|tomorrow|monday|tuesday|wednesday|thursday|friday|saturday|sunday|january|february|march|april|june|july|august|september|october|november|december|calendar|schedule|deadline|period|era|age|future|past|present|soon|early|late|always|often|sometimes|never|annual|daily|weekly|monthly)\b", re.I)),
    ("family_people", "Gia đình & Con người",
     re.compile(r"\b(gia đình|bố|mẹ|cha|má|ba|anh trai|em trai|chị gái|em gái|ông|bà|vợ|chồng|con trai|con gái|con cái|cháu|chú|bác|cô|dì|cậu|họ hàng|tổ tiên|hôn nhân|cưới|ly hôn|đám cưới|trẻ em|đứa trẻ|bé|thanh niên|người lớn|người già|phụ nữ|đàn ông|bạn bè|bạn thân|hàng xóm|khách|cư dân|dân|nhân loại|con người|em bé|trưởng thành|cặp đôi)\b", re.I),
     re.compile(r"\b(family|father|dad|mother|mom|parent|brother|sister|sibling|grandfather|grandmother|grandparent|husband|wife|spouse|son|daughter|child|children|baby|infant|uncle|aunt|cousin|nephew|niece|relative|ancestor|marriage|wedding|divorce|couple|adult|elderly|youth|teenager|man|woman|boy|girl|friend|neighbor|neighbour|guest|visitor|citizen|resident|human|people|person|crowd|generation)\b", re.I)),
    ("food_drink", "Ẩm thực & Đồ uống",
     re.compile(r"\b(ăn|uống|cơm|gạo|bánh mì|bánh|mì|phở|cháo|súp|canh|thịt|bò|lợn|heo|gà|cá|tôm|cua|mực|trứng|rau|củ|quả|trái cây|táo|cam|chuối|nho|dâu|sữa|bơ|phô mai|trà|cà phê|nước ép|rượu|bia|nước ngọt|muối|đường|tiêu|tỏi|hành|nước mắm|xì dầu|giấm|dầu ăn|gia vị|món ăn|bữa sáng|bữa trưa|bữa tối|bữa ăn|nhà hàng|quán ăn|nấu|chiên|xào|luộc|nướng|ngon|ngọt|cay|mặn|chua|đắng|đói|khát|thực phẩm|đồ ăn|đồ uống|hương vị|thực đơn)\b", re.I),
     re.compile(r"\b(food|meal|breakfast|lunch|dinner|supper|rice|bread|noodle|soup|meat|beef|pork|chicken|fish|shrimp|egg|vegetable|fruit|apple|orange|banana|grape|strawberry|milk|butter|cheese|tea|coffee|juice|wine|beer|alcohol|drink|beverage|salt|sugar|pepper|sauce|vinegar|oil|spice|restaurant|cafe|cook|boil|fry|bake|roast|delicious|tasty|sweet|spicy|salty|sour|bitter|hungry|thirsty|flavor|flavour|menu|dish|snack|dessert|cake|candy)\b", re.I)),
    ("clothing_shopping", "Mua sắm & Trang phục",
     re.compile(r"\b(áo|quần|váy|đầm|giày|dép|ủng|mũ|nón|tất|vớ|găng tay|khăn|thắt lưng|cà vạt|túi xách|ví|nhẫn|vòng|đồng phục|trang phục|thời trang|vải|lụa|len|da|màu|đỏ|xanh|vàng|trắng|đen|nâu|hồng|tím|xám|mua|bán|giá|tiền|trả tiền|thanh toán|giảm giá|khuyến mãi|cửa hàng|siêu thị|chợ|hóa đơn|thuê|đặt hàng|đổi trả|rẻ|đắt|mặc|đeo|đi giày|thử đồ|mẫu mã|cỡ|kích thước)\b", re.I),
     re.compile(r"\b(clothes|clothing|shirt|pants|trousers|skirt|dress|coat|jacket|sweater|shoe|shoes|boot|sandal|hat|cap|sock|socks|glove|scarf|belt|tie|necktie|bag|wallet|purse|ring|necklace|uniform|fashion|fabric|cloth|silk|wool|cotton|color|colour|red|blue|green|yellow|white|black|brown|pink|purple|gray|grey|buy|sell|shop|store|market|supermarket|price|cost|pay|payment|discount|sale|receipt|bill|rent|order|cheap|expensive|wear|put on|size|brand|customer)\b", re.I)),
    ("home_objects", "Nhà cửa & Đồ dùng hàng ngày",
     re.compile(r"\b(nhà ở|căn hộ|phòng|cửa sổ|cửa|tường|sàn|trần|mái|cầu thang|ban công|sân|vườn|giường|nệm|gối|chăn|bàn|ghế|tủ|kệ|bếp|lò|tủ lạnh|máy giặt|máy lạnh|điều hòa|quạt|đèn|chìa khóa|ổ khóa|đồng hồ|gương|dao|kéo|thìa|dĩa|đũa|bát|chén|đĩa|cốc|ly|ấm|nồi|chảo|chai|lọ|hộp|rác|xà phòng|khăn tắm|bàn chải|giấy|bút|sách|túi|ô|dù|dây|vải|đồ vật|nội thất|gia dụng|dụng cụ|máy hút bụi|dọn dẹp|giặt)\b", re.I),
     re.compile(r"\b(house|home|apartment|room|kitchen|bedroom|bathroom|toilet|door|window|wall|floor|ceiling|roof|stairs|balcony|garden|yard|bed|pillow|blanket|desk|table|chair|sofa|shelf|cabinet|closet|stove|fridge|refrigerator|washing machine|air conditioner|fan|lamp|light|key|lock|clock|watch|mirror|knife|scissors|spoon|fork|chopstick|bowl|plate|dish|cup|glass|pot|pan|bottle|box|trash|garbage|soap|towel|toothbrush|umbrella|bag|furniture|tool|utensil|appliance|clean|wash|laundry)\b", re.I)),
    ("school_edu", "Trường học & Học tập",
     re.compile(r"\b(trường|lớp|học|dạy|giáo viên|thầy|cô giáo|học sinh|sinh viên|giáo sư|đại học|tiểu học|trung học|bài tập|bài học|kiểm tra|thi|kỳ thi|điểm|tốt nghiệp|nhập học|học bổng|học phí|từ điển|vở|thư viện|môn học|toán|vật lý|hóa học|lịch sử|địa lý|văn học|ngôn ngữ|tiếng nhật|tiếng anh|chữ|từ vựng|ngữ pháp|câu|đọc hiểu|viết|luyện tập|nghiên cứu|luận văn|giáo dục|bằng cấp|kiến thức|kỹ năng|phương pháp)\b", re.I),
     re.compile(r"\b(school|class|classroom|lesson|course|study|learn|teach|teacher|professor|student|pupil|university|college|academy|homework|assignment|test|exam|examination|grade|score|graduate|graduation|tuition|scholarship|dictionary|notebook|textbook|library|subject|math|mathematics|physics|chemistry|history|geography|literature|language|grammar|vocabulary|sentence|word|character|kanji|essay|thesis|research|education|degree|diploma|knowledge|lecture|seminar)\b", re.I)),
    ("work_business", "Công việc, Kinh doanh & Tài chính",
     re.compile(r"\b(công ty|doanh nghiệp|văn phòng|nhân viên|công nhân|giám đốc|chủ tịch|sếp|trưởng phòng|đồng nghiệp|nghề nghiệp|việc làm|tuyển dụng|phỏng vấn|lương|thưởng|tăng ca|nghỉ phép|hợp đồng|họp|hội nghị|dự án|báo cáo|tài liệu|kế hoạch|mục tiêu|đối tác|kinh doanh|thương mại|giao dịch|thị trường|đầu tư|ngân hàng|tài chính|kinh tế|vốn|lợi nhuận|thua lỗ|chi phí|ngân sách|thuế|cổ phiếu|nợ|vay|tiết kiệm|tài khoản|phá sản|sản xuất|nhà máy|quản lý|chiến lược|thương hiệu|bảo hiểm)\b", re.I),
     re.compile(r"\b(company|corporation|firm|business|office|employee|worker|staff|boss|manager|director|president|ceo|colleague|career|job|occupation|employment|hire|recruit|interview|salary|wage|bonus|overtime|contract|meeting|conference|project|report|document|plan|proposal|client|partner|trade|commerce|market|investment|invest|bank|finance|economy|economic|capital|profit|loss|expense|cost|budget|tax|stock|share|debt|loan|savings|account|bankruptcy|factory|manufacture|production|management|strategy|insurance|industry|export|import)\b", re.I)),
    ("travel_transport", "Giao thông, Di chuyển & Du lịch",
     re.compile(r"\b(giao thông|đường|phố|ngã tư|vỉa hè|ga|nhà ga|tàu điện|tàu hỏa|xe buýt|ô tô|xe hơi|xe đạp|xe máy|taxi|máy bay|sân bay|tàu thủy|thuyền|cảng|vé|hộ chiếu|visa|hành lý|vali|du lịch|chuyến đi|khách sạn|nhà nghỉ|bản đồ|hướng|phía bắc|phía nam|phía đông|phía tây|bên trái|bên phải|lái xe|đỗ xe|kẹt xe|tai nạn|tốc độ|chuyến bay|khởi hành|đến nơi|chuyển tàu|đặt phòng|hướng dẫn viên|tham quan|quà lưu niệm)\b", re.I),
     re.compile(r"\b(traffic|road|street|avenue|intersection|sidewalk|highway|station|train|subway|metro|bus|car|automobile|bicycle|bike|motorcycle|taxi|airplane|plane|flight|airport|ship|boat|port|harbor|ticket|passport|visa|luggage|baggage|suitcase|travel|trip|journey|tour|tourism|hotel|inn|map|direction|north|south|east|west|drive|park|parking|accident|speed|departure|arrival|transfer|sightseeing|souvenir|passenger|route|fare)\b", re.I)),
    ("places_city", "Địa điểm, Đô thị & Kiến trúc",
     re.compile(r"\b(thành phố|đô thị|thị trấn|làng|xã|huyện|quận|tỉnh|bang|thủ đô|quốc gia|đất nước|biên giới|nông thôn|khu vực|địa điểm|vị trí|chỗ|công viên|đền|chùa|nhà thờ|bảo tàng|triển lãm|rạp|sân vận động|bưu điện|tòa nhà|cao ốc|cầu|tháp|đường hầm|lâu đài|kiến trúc|xây dựng|quảng trường|cơ sở|trụ sở|vùng|miền|khu phố|môi trường sống)\b", re.I),
     re.compile(r"\b(city|urban|town|village|district|ward|prefecture|province|state|capital|country|nation|border|rural|countryside|region|area|district|zone|place|location|spot|park|shrine|temple|church|museum|gallery|theater|theatre|cinema|stadium|post office|building|skyscraper|bridge|tower|tunnel|castle|architecture|construction|square|plaza|facility|headquarters|neighborhood|suburb|address)\b", re.I)),
    ("nature_weather", "Thiên nhiên, Thời tiết & Môi trường",
     re.compile(r"\b(thời tiết|nắng|mưa|gió|bão|lốc|tuyết|sương mù|mây|sấm|chớp|lũ|lụt|hạn hán|động đất|sóng thần|thiên tai|khí hậu|nhiệt độ|ẩm|khô|ấm|mát|nóng|lạnh|núi|đồi|sông|suối|biển|đại dương|hồ|ao|đảo|bờ|rừng|cây|hoa|cỏ|lá|rễ|hạt|đất|đá|cát|lửa|nước|bầu trời|sao|mặt trời|mặt trăng|trái đất|vũ trụ|động vật|thú|chim|côn trùng|môi trường|ô nhiễm|sinh thái|tái chế|tài nguyên|năng lượng|mặt đất|cảnh quan)\b", re.I),
     re.compile(r"\b(weather|sunny|sunshine|rain|wind|storm|typhoon|hurricane|snow|fog|mist|cloud|thunder|lightning|flood|drought|earthquake|tsunami|disaster|climate|temperature|humid|humidity|dry|warm|cool|hot|cold|mountain|hill|river|stream|sea|ocean|lake|pond|island|coast|beach|forest|woods|tree|flower|grass|leaf|root|seed|soil|earth|stone|rock|sand|fire|sky|star|sun|moon|planet|space|universe|animal|bird|insect|bug|dog|cat|horse|cow|environment|pollution|ecology|recycle|resource|energy|nature|landscape|wildlife)\b", re.I)),
    ("body_health", "Cơ thể, Y tế & Sức khỏe",
     re.compile(r"\b(đầu|tóc|mặt|mắt|lông mày|tai|mũi|miệng|môi|răng|lưỡi|cằm|má|cổ|họng|vai|lưng|ngực|bụng|eo|tay|cánh tay|ngón tay|móng|chân|đầu gối|mắt cá|da|xương|cơ bắp|máu|tim|phổi|gan|dạ dày|não|thần kinh|cơ thể|sức khỏe|bệnh|ốm|đau|sốt|ho|cảm|dị ứng|viêm|vết thương|chấn thương|chảy máu|thuốc|tiêm|bác sĩ|y tá|bệnh viện|phòng khám|khám|chữa|phẫu thuật|dinh dưỡng|ngủ|nghỉ ngơi|mệt mỏi|thể lực|tập thể dục|cân nặng|chiều cao|y tế|tử vong|mang thai|hơi thở)\b", re.I),
     re.compile(r"\b(head|hair|face|eye|eyebrow|ear|nose|mouth|lip|tooth|teeth|tongue|chin|cheek|neck|throat|shoulder|back|chest|stomach|belly|waist|arm|hand|finger|nail|leg|foot|feet|knee|ankle|skin|bone|muscle|blood|heart|lung|liver|brain|nerve|body|health|healthy|ill|illness|sick|sickness|disease|pain|ache|fever|cough|cold|allergy|wound|injury|bleed|medicine|drug|pill|vaccine|doctor|nurse|hospital|clinic|treatment|surgery|operation|nutrition|diet|sleep|rest|tired|fatigue|exercise|fitness|weight|height|medical|breath|breathing|pregnant|symptom)\b", re.I)),
    ("emotion_mind", "Cảm xúc, Tâm lý & Tính cách",
     re.compile(r"\b(vui|buồn|giận|tức|sợ|lo lắng|lo|hồi hộp|ngạc nhiên|bất ngờ|xấu hổ|ngại|ghen|ghét|yêu|thương|thích|nhớ|quên|hy vọng|ước|thất vọng|hạnh phúc|đau khổ|cô đơn|căng thẳng|bình tĩnh|tự tin|tự hào|biết ơn|hối hận|tha thứ|cảm xúc|cảm giác|tâm trạng|tâm lý|suy nghĩ|tư duy|tính cách|tử tế|tốt bụng|lịch sự|thân thiện|nghiêm túc|chăm chỉ|lười|thông minh|ngu|ngốc|dũng cảm|trung thực|ích kỷ|kiên nhẫn|ham muốn|đam mê|ấn tượng|chú ý|tập trung|nhận thức)\b", re.I),
     re.compile(r"\b(happy|happiness|glad|joy|sad|sadness|angry|anger|mad|fear|afraid|scared|worry|worried|anxious|nervous|surprise|surprised|shock|ashamed|embarrassed|shy|jealous|envy|hate|dislike|love|fond|miss|hope|wish|disappoint|regret|forgive|grateful|thankful|proud|pride|confident|calm|lonely|stress|emotion|feeling|mood|psychology|mental|mind|think|thought|memory|personality|character|kind|polite|friendly|serious|diligent|lazy|smart|clever|wise|foolish|stupid|brave|courage|honest|selfish|patient|desire|passion|impression|attitude|mindset|awareness)\b", re.I)),
    ("society_law", "Xã hội, Chính trị & Pháp luật",
     re.compile(r"\b(chính phủ|nhà nước|chính trị|quốc hội|bầu cử|bỏ phiếu|ứng cử|tổng thống|thủ tướng|bộ trưởng|đảng|chính sách|pháp luật|luật|hiến pháp|quy định|tòa án|thẩm phán|luật sư|cảnh sát|tội phạm|tù|hình phạt|kiện|bằng chứng|quyền|nghĩa vụ|trách nhiệm|dân chủ|tự do|bình đẳng|xã hội|cộng đồng|dân số|văn hóa|truyền thống|phong tục|tôn giáo|lễ hội|lịch sử|chiến tranh|hòa bình|quân đội|vũ khí|ngoại giao|quốc tế|hiệp ước|dư luận|biểu tình|phúc lợi|nhân quyền|đạo đức|tội)\b", re.I),
     re.compile(r"\b(government|politics|political|parliament|congress|election|vote|candidate|president|prime minister|minister|party|policy|law|legal|constitution|regulation|rule|court|judge|lawyer|attorney|police|crime|criminal|prison|jail|punishment|penalty|lawsuit|evidence|proof|right|rights|duty|obligation|responsibility|democracy|freedom|liberty|equality|society|social|community|population|culture|tradition|custom|religion|festival|ceremony|war|peace|army|military|weapon|diplomacy|international|treaty|public opinion|protest|welfare|ethics|moral)\b", re.I)),
    ("tech_media_art", "Công nghệ, Khoa học & Truyền thông",
     re.compile(r"\b(máy tính|phần mềm|phần cứng|mạng|internet|web|dữ liệu|thông tin|hệ thống|công nghệ|kỹ thuật|khoa học|thiết bị|máy móc|động cơ|điện tử|điện thoại|robot|điện|sóng|tín hiệu|liên lạc|phát sóng|truyền hình|tivi|đài|radio|báo|tạp chí|tin tức|bài viết|quảng cáo|truyền thông|ảnh|nhiếp ảnh|phim|video|âm nhạc|bài hát|nhạc cụ|hát|vẽ|tranh|nghệ thuật|tiểu thuyết|thơ|kịch|sân khấu|văn học|giải trí|trò chơi|thể thao|bóng đá|bóng chày|bơi|chạy|tập luyện|hội họa|thiết kế)\b", re.I),
     re.compile(r"\b(computer|pc|software|hardware|network|internet|online|website|data|information|system|technology|tech|engineering|science|scientific|device|machine|machinery|engine|motor|electronic|robot|electricity|electric|wave|signal|communication|broadcast|television|tv|radio|newspaper|magazine|news|article|media|press|advertisement|ad|photo|photograph|camera|movie|film|video|music|song|instrument|art|painting|drawing|novel|poem|poetry|drama|theater|entertainment|game|sport|sports|soccer|football|baseball|tennis|swim|design|digital|experiment|theory|formula)\b", re.I)),
]

THEME_POS_FALLBACK = {
    "Động từ": ("verbs", "Động từ cốt lõi"),
    "Tính từ い": ("adj_i", "Tính từ đuôi い"),
    "Tính từ な": ("adj_na", "Tính từ đuôi な"),
    "Tính từ": ("adj_other", "Tính từ & Trạng thái"),
    "Phó từ": ("adv_conj", "Phó từ & Cách thức"),
    "Liên từ": ("adv_conj", "Liên từ & Nối câu"),
    "Thán từ": ("greetings", "Chào hỏi & Giao tiếp"),
    "Đại từ": ("greetings", "Chào hỏi & Giao tiếp"),
    "Lượng từ": ("numbers", "Số đếm & Lượng từ"),
    "Cụm từ": ("expressions", "Cụm từ & Quán dụng ngữ"),
}

THEME_ORDER = [
    "greetings", "numbers", "time", "family_people", "school_edu",
    "food_drink", "home_objects", "travel_transport", "places_city",
    "nature_weather", "clothing_shopping", "body_health", "emotion_mind",
    "work_business", "society_law", "tech_media_art",
    "nouns_action", "nouns_general",
    "verbs", "adj_i", "adj_na", "adj_other", "adv_conj", "expressions",
]

THEME_DEFAULT_TITLE: dict[str, tuple[str, str]] = {
    "greetings": ("挨拶・会話", "Chào hỏi & Giao tiếp"),
    "numbers": ("数・助数詞", "Số đếm & Lượng từ"),
    "time": ("時間・曜日・季節", "Thời gian, Ngày & Mùa"),
    "family_people": ("家族・人間", "Gia đình & Con người"),
    "school_edu": ("学校・学習", "Trường học & Học tập"),
    "food_drink": ("食・飲み物", "Ẩm thực & Đồ uống"),
    "home_objects": ("住まい・日用品", "Nhà cửa & Đồ dùng"),
    "travel_transport": ("交通・旅行", "Giao thông & Du lịch"),
    "places_city": ("場所・都市・建築", "Địa điểm & Đô thị"),
    "nature_weather": ("自然・天気・環境", "Thiên nhiên & Thời tiết"),
    "clothing_shopping": ("買い物・服", "Mua sắm & Trang phục"),
    "body_health": ("体・健康・医療", "Cơ thể & Sức khỏe"),
    "emotion_mind": ("感情・心理・性格", "Cảm xúc & Tính cách"),
    "work_business": ("仕事・ビジネス・経済", "Công việc & Kinh doanh"),
    "society_law": ("社会・政治・法律", "Xã hội & Pháp luật"),
    "tech_media_art": ("技術・科学・メディア", "Công nghệ & Truyền thông"),
    "nouns_action": ("行為・出来事", "Danh từ hành động & Sự kiện"),
    "nouns_general": ("概念・生活名詞", "Danh từ khái niệm & Đời sống"),
    "verbs": ("基本動詞", "Động từ cốt lõi"),
    "adj_i": ("い形容詞", "Tính từ đuôi い"),
    "adj_na": ("な形容詞", "Tính từ đuôi な"),
    "adj_other": ("形容詞・状態", "Tính từ & Trạng thái"),
    "adv_conj": ("副詞・接続詞", "Phó từ & Liên từ"),
    "expressions": ("表現・慣用句", "Cụm từ & Quán dụng ngữ"),
}

BILINGUAL_TITLE_RE = re.compile(r"^[\u3040-\u30FF\u4E00-\u9FFFー・〜①②③？\s]+\([^()]+\)$")

WORD_TYPE_USAGE_VI = {
    "Danh từ / する": "Dùng được với する để tạo động từ",
    "Danh từ": "Danh từ thông dụng",
    "Động từ": "Động từ thông dụng",
    "Tính từ い": "Tính từ đuôi い",
    "Tính từ な": "Tính từ đuôi な (thêm な trước danh từ)",
    "Tính từ": "Tính từ / từ chỉ trạng thái",
    "Phó từ": "Phó từ bổ nghĩa cho động từ hoặc tính từ",
    "Liên từ": "Liên từ nối mệnh đề hoặc câu",
    "Đại từ": "Đại từ xưng hô / chỉ định",
    "Lượng từ": "Đơn vị đếm / lượng từ",
    "Thán từ": "Thán từ biểu đạt cảm xúc trong giao tiếp",
    "Cụm từ": "Cụm từ cố định dùng trong giao tiếp",
}

PITCH_TYPE_VI = {
    0: "Heiban",
    1: "Atamadaka",
}


def nfc(s: str) -> str:
    return unicodedata.normalize("NFC", s)


def nfc_deep(obj):
    if isinstance(obj, str):
        return unicodedata.normalize("NFC", obj)
    if isinstance(obj, dict):
        return {nfc_deep(k): nfc_deep(v) for k, v in obj.items()}
    if isinstance(obj, list):
        return [nfc_deep(v) for v in obj]
    return obj


def count_nfd_strings(obj) -> tuple[int, list[str]]:
    count = 0
    samples: list[str] = []

    def walk(x) -> None:
        nonlocal count
        if isinstance(x, str):
            if x != unicodedata.normalize("NFC", x):
                count += 1
                if len(samples) < 5:
                    samples.append(x)
        elif isinstance(x, dict):
            for k, v in x.items():
                walk(k)
                walk(v)
        elif isinstance(x, list):
            for v in x:
                walk(v)

    walk(obj)
    return count, samples


def fetch_bytes(url: str, cache_name: str, max_bytes: int = MAX_FETCH_BYTES) -> bytes:
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    p = CACHE_DIR / cache_name
    if p.exists():
        if p.stat().st_size > max_bytes:
            raise ValueError(f"Cached file {p} exceeds {max_bytes} bytes")
        return p.read_bytes()
    print(f"Downloading {url} ...")
    req = urllib.request.Request(url, headers={"User-Agent": "KotoJP-VocabBuilder/5.0"})
    chunks: list[bytes] = []
    total = 0
    with urllib.request.urlopen(req, timeout=60) as resp:
        while True:
            chunk = resp.read(65536)
            if not chunk:
                break
            total += len(chunk)
            if total > max_bytes:
                raise ValueError(f"Download from {url} exceeded {max_bytes} bytes")
            chunks.append(chunk)
    data = b"".join(chunks)
    p.write_bytes(data)
    return data


def kata_to_hira(s: str) -> str:
    return "".join(chr(ord(c) - 0x60) if 0x30A1 <= ord(c) <= 0x30F6 else c for c in s)


def is_kanji(ch: str) -> bool:
    u = ord(ch)
    return (0x4E00 <= u <= 0x9FFF) or (0x3400 <= u <= 0x4DBF) or u == 0x3005


def load_jmdict_index() -> tuple[dict[str, str], dict[str, set[str]]]:
    """Load offline jmdict_common.tgz -> (kanji->common_kana, surface->pos_tag_set)."""
    tgz_path = CACHE_DIR / "jmdict_common.tgz"
    if not tgz_path.exists():
        raise FileNotFoundError(f"Missing cached JMdict: {tgz_path}")
    with tarfile.open(tgz_path, "r:gz") as tf:
        m = next(x for x in tf.getmembers() if x.name.endswith(".json"))
        if m.size > MAX_TAR_EXTRACT_BYTES:
            raise ValueError(f"JMdict member {m.name} too large: {m.size} bytes")
        f = tf.extractfile(m)
        assert f is not None
        raw = f.read(MAX_TAR_EXTRACT_BYTES + 1)
        if len(raw) > MAX_TAR_EXTRACT_BYTES:
            raise ValueError(f"JMdict member {m.name} exceeded {MAX_TAR_EXTRACT_BYTES} bytes")
        jmdict = json.loads(raw.decode("utf-8"))

    read_map: dict[str, str] = {}
    pos_map: dict[str, set[str]] = {}
    for w in jmdict.get("words", []):
        kanjis = w.get("kanji") or []
        kanas = w.get("kana") or []
        if not kanas:
            continue
        common_r = [r["text"] for r in kanas if r.get("common")]
        r0 = common_r[0] if common_r else kanas[0]["text"]
        pos_all: set[str] = set()
        for s in (w.get("sense") or [])[:2]:
            pos_all.update(s.get("partOfSpeech") or [])
        for k in kanjis:
            t = k["text"]
            if t not in read_map or k.get("common"):
                read_map.setdefault(t, r0)
            if t not in pos_map:
                pos_map[t] = set(pos_all)
            else:
                pos_map[t].update(pos_all)
        if r0 not in pos_map:
            pos_map[r0] = set(pos_all)
        else:
            pos_map[r0].update(pos_all)
    return read_map, pos_map


def build_reading_map(jm_read: dict[str, str]) -> dict[str, str]:
    rm: dict[str, str] = {}
    # Seed from cached neko N5-N1 vocab entries first
    for lvl in ("n5", "n4", "n3", "n2", "n1"):
        p = CACHE_DIR / f"neko_{lvl}.json"
        if not p.exists():
            continue
        for it in json.loads(p.read_text("utf-8")):
            k = nfc((it.get("kanji") or "").strip())
            r = nfc((it.get("kana") or "").strip())
            if k and r and k not in rm:
                rm[k] = kata_to_hira(r)
    # Fill remaining from JMdict common
    for k, r in jm_read.items():
        if k not in rm:
            rm[k] = kata_to_hira(r)
    # Curated overrides take highest priority for ambiguous single-kanji & high-frequency stems
    for k, r in CURATED_READINGS.items():
        rm[k] = kata_to_hira(r)
    return rm


# Minimal Japanese verb/adjective stem de-inflector -> lookup dictionary form in reading_map.
_STEM_TO_DICT_SUFFIXES: list[tuple[str, list[tuple[str, str]]]] = [
    ("っ", [("う", "っ"), ("つ", "っ"), ("る", "っ")]),
    ("ん", [("む", "ん"), ("ぶ", "ん"), ("ぬ", "ん")]),
    ("い", [("く", "い"), ("ぐ", "い"), ("", "い")]),
    ("し", [("す", "し")]),
    ("き", [("く", "き")]),
    ("ぎ", [("ぐ", "ぎ")]),
    ("み", [("む", "み")]),
    ("び", [("ぶ", "び")]),
    ("に", [("ぬ", "に")]),
    ("ち", [("つ", "ち")]),
    ("り", [("る", "り")]),
    ("か", [("く", "か")]),
    ("が", [("ぐ", "が")]),
    ("さ", [("す", "さ")]),
    ("た", [("つ", "た")]),
    ("な", [("ぬ", "な")]),
    ("ば", [("ぶ", "ば")]),
    ("ま", [("む", "ま")]),
    ("ら", [("る", "ら")]),
    ("わ", [("う", "わ")]),
    ("え", [("える", "え"), ("う", "え")]),
    ("け", [("ける", "け"), ("く", "け")]),
    ("げ", [("げる", "げ"), ("ぐ", "げ")]),
    ("せ", [("せる", "せ"), ("す", "せ")]),
    ("て", [("てる", "て"), ("つ", "て")]),
    ("ね", [("ねる", "ね"), ("ぬ", "ね")]),
    ("べ", [("べる", "べ"), ("ぶ", "べ")]),
    ("め", [("める", "め"), ("む", "め")]),
    ("れ", [("れる", "れ"), ("る", "れ")]),
    ("く", [("い", "く")]),
]


def resolve_kanji_segment(base: str, reading_map: dict[str, str]) -> str:
    """Resolve a missing-ruby kanji segment safely via dictionary + de-inflector."""
    if base in reading_map:
        return reading_map[base]

    # Try stripping trailing kana okurigana and looking up dictionary form
    if len(base) >= 2:
        for suf, repls in _STEM_TO_DICT_SUFFIXES:
            if base.endswith(suf):
                stem = base[: -len(suf)]
                if not stem:
                    continue
                for dict_suf, target_suf in repls:
                    cand = stem + dict_suf
                    if cand in reading_map:
                        full_r = reading_map[cand]
                        if dict_suf == "":
                            return full_r + target_suf
                        h_dict = kata_to_hira(dict_suf)
                        if full_r.endswith(h_dict):
                            return full_r[: -len(h_dict)] + target_suf
                # Ichidan verb stem fallback: stem + る
                if suf in ("い", "え", "け", "げ", "せ", "て", "ね", "べ", "め", "れ", "し", "き", "ぎ", "み", "び", "ち", "り"):
                    cand_ru = base + "る"
                    if cand_ru in reading_map and reading_map[cand_ru].endswith("る"):
                        return reading_map[cand_ru][:-1]

    # Try appending る (e.g., 見 -> 見る, 寝 -> 寝る)
    if base + "る" in reading_map and reading_map[base + "る"].endswith("る"):
        return reading_map[base + "る"][:-1]
    # Try appending い (e.g., 暑 -> 暑い)
    if base + "い" in reading_map and reading_map[base + "い"].endswith("い"):
        return reading_map[base + "い"][:-1]
    # Try stripping 々 or splitting compound kanji only if every part is known
    if len(base) >= 2 and all(is_kanji(c) for c in base):
        # Greedy longest-prefix match inside compound
        out: list[str] = []
        i = 0
        ok = True
        while i < len(base):
            matched = False
            for j in range(len(base), i, -1):
                sub = base[i:j]
                if sub in reading_map and not (len(sub) == 1 and j - i == len(base)):
                    out.append(reading_map[sub])
                    i = j
                    matched = True
                    break
            if not matched:
                if base[i] in reading_map:
                    out.append(reading_map[base[i]])
                    i += 1
                else:
                    ok = False
                    break
        if ok and out:
            return "".join(out)
    return ""


def kana_to_romaji(kana: str) -> str:
    h = kata_to_hira(kana.strip())
    out: list[str] = []
    i = 0
    n = len(h)
    geminate = False
    while i < n:
        ch = h[i]
        if ch == "っ":
            geminate = True
            i += 1
            continue
        if ch == "ー":
            if out and out[-1] and out[-1][-1] in "aeiou":
                out.append(out[-1][-1])
            i += 1
            continue
        if i + 1 < n and h[i : i + 2] in _ROMAJI_DIGRAPHS:
            syl = _ROMAJI_DIGRAPHS[h[i : i + 2]]
            i += 2
        elif ch in _ROMAJI_MONO:
            syl = _ROMAJI_MONO[ch]
            i += 1
        elif ch in "。、！？!?.,・「」『』（）() ":
            sep = {"。": ".", "、": ", ", "！": "!", "？": "?", " ": " "}.get(ch, "")
            if sep:
                out.append(sep)
            geminate = False
            i += 1
            continue
        else:
            out.append(ch)
            geminate = False
            i += 1
            continue
        if geminate and syl:
            if syl.startswith("ch"):
                out.append("t")
            elif syl[0] in "bcdfghjklmnpqrstvwxyz":
                out.append(syl[0])
            geminate = False
        out.append(syl)
    text = "".join(out)
    text = re.sub(r"\s+", " ", text).strip()
    return text


_STANDALONE_PARTICLES = {"は": "wa", "へ": "e", "を": "o"}
_WORD_BOUNDARY_PARTICLES = (
    "は", "が", "を", "に", "で", "へ", "と", "も", "の", "から", "まで", "より", "けど", "のに", "ので",
)


def _split_kana_clauses(kana: str) -> list[str]:
    """Light spacing only for obvious particle-surrounded long runs inside plain kana chunks."""
    # Keep short chunks intact so verb stems like '食べ'+'ました' stay joined.
    if len(kana) <= 10:
        return [kana]
    # Split gently after common trailing punctuation-free particles when flanked by words.
    s = kana
    for p in ("から", "まで", "けど", "のに", "ので", "では"):
        s = s.replace(p, f" {p} ")
    return [tok for tok in s.split() if tok]


def furigana_to_romaji(example: dict, reading_map: dict[str, str]) -> str:
    """Convert example furigana to clean, spaced Romaji using ruby + JMdict/neko/de-inflector."""
    furi = example.get("furigana")
    if not isinstance(furi, list) or not furi:
        return ""

    # Pre-merge adjacent furigana segments when their combined kanji matches CURATED_READINGS
    # (fixes Tatoeba splits like 誕生+日, 金曜+日, 十一+月, 十+日 -> たんじょうび, きんようび, じゅういちがつ, とおか).
    merged_furi: list[dict] = []
    idx_seg = 0
    while idx_seg < len(furi):
        seg = furi[idx_seg]
        if not isinstance(seg, dict):
            return ""
        if idx_seg + 2 < len(furi) and isinstance(furi[idx_seg + 1], dict) and isinstance(furi[idx_seg + 2], dict):
            b1 = nfc((seg.get("base") or "").strip())
            b2 = nfc((furi[idx_seg + 1].get("base") or "").strip())
            b3 = nfc((furi[idx_seg + 2].get("base") or "").strip())
            r2 = nfc((furi[idx_seg + 1].get("ruby") or "").strip())
            r3 = nfc((furi[idx_seg + 2].get("ruby") or "").strip())
            if b1 and b2 and b3 and not (r2 and r3) and (b1 + b2 + b3) in CURATED_READINGS:
                merged_furi.append({"base": b1 + b2 + b3, "ruby": CURATED_READINGS[b1 + b2 + b3]})
                idx_seg += 3
                continue
        if idx_seg + 1 < len(furi) and isinstance(furi[idx_seg + 1], dict):
            b1 = nfc((seg.get("base") or "").strip())
            b2 = nfc((furi[idx_seg + 1].get("base") or "").strip())
            r2 = nfc((furi[idx_seg + 1].get("ruby") or "").strip())
            if b1 and b2 and not r2 and (b1 + b2) in CURATED_READINGS:
                merged_furi.append({"base": b1 + b2, "ruby": CURATED_READINGS[b1 + b2]})
                idx_seg += 2
                continue
        merged_furi.append(seg)
        idx_seg += 1

    # First resolve every segment into (kana_or_punct, is_ruby, is_particle)
    tokens: list[tuple[str, bool, bool]] = []
    for seg in merged_furi:
        ruby = nfc((seg.get("ruby") or "").strip())
        base = nfc((seg.get("base") or "").strip())
        if not ruby and any(is_kanji(c) for c in base):
            resolved = resolve_kanji_segment(base, reading_map)
            if not resolved:
                return ""
            ruby = resolved
        raw_tok = ruby if ruby else base
        if not raw_tok:
            continue
        is_explicit_word = bool(ruby)
        if not is_explicit_word and raw_tok in _STANDALONE_PARTICLES:
            tokens.append((_STANDALONE_PARTICLES[raw_tok], False, True))
        else:
            tokens.append((kata_to_hira(raw_tok), is_explicit_word, False))

    words: list[str] = []
    buf: list[str] = []

    def flush() -> None:
        if not buf:
            return
        joined = "".join(buf)
        buf.clear()
        for chunk in _split_kana_clauses(joined):
            rom = kana_to_romaji(chunk)
            if rom:
                words.append(rom)

    for idx, (tok, is_word, is_part) in enumerate(tokens):
        if tok in ("。", "！", "？"):
            flush()
            punct = {"。": ".", "！": "!", "？": "?"}[tok]
            if words:
                words[-1] += punct
            continue
        if tok == "、":
            flush()
            if words:
                words[-1] += ","
            continue
        if tok in ("「", "」", "『", "』", "（", "）", "(", ")", "・", "\"", "”", "“"):
            flush()
            continue
        if is_part:
            flush()
            words.append(tok)
            continue
        # Start a new word boundary before a kanji/ruby word unless preceded by honorific お/ご
        prev_buf = "".join(buf)
        if is_word and buf and prev_buf not in ("お", "ご", "ん"):
            flush()
        # Separate standalone trailing 'か' question particle from previous ruby word
        if not is_word and buf and tok in ("か", "よ", "ね", "な") and idx == len(tokens) - 1:
            flush()
            words.append(kana_to_romaji(tok))
            continue
        # Separate common phrase breaks after plain 'が'/'に'/'で'/'を'/'は' inside non-ruby runs,
        # while NEVER splitting copula 'です'/'でした'/'でしょう'/'では'!
        if not is_word and re.fullmatch(r"[ぁ-んー]+", tok) and len(tok) >= 2 and tok[0] in ("が", "に", "で", "と", "も", "の"):
            is_copula = tok.startswith(("です", "でした", "でしょう", "では", "でも", "でし"))
            if not is_copula and buf and idx > 0 and tokens[idx - 1][1]:
                flush()
                words.append(kana_to_romaji(tok[0]))
                buf.append(tok[1:])
                continue
        buf.append(tok)

    flush()
    s = " ".join(words).strip()
    s = re.sub(r"\s+([.,!?])", r"\1", s)
    s = re.sub(r"\s+", " ", s)
    if not s or any(is_kanji(c) for c in s):
        return ""
    return s[0].upper() + s[1:]


def normalize_word_type(
    pos: str,
    kanji: str = "",
    kana: str = "",
    jm_pos_map: dict[str, set[str]] | None = None,
) -> str:
    """Classify POS accurately — NEVER label pure Katakana nouns or n/vs nouns as bare 'Động từ'."""
    p = (pos or "").lower().strip()
    jp_tags: set[str] = set()
    if jm_pos_map:
        jp_tags = jm_pos_map.get(kanji) or jm_pos_map.get(kana) or set()

    has_noun = "danh từ" in p
    has_verb = "động từ" in p
    has_adj_i = "tính từ đuôi i" in p or "tính từ i" in p
    has_adj_na = "tính từ đuôi na" in p or "tính từ na" in p

    # Katakana-only entries: strictly noun or noun/する (unless literally ending in する)
    if KATA_ONLY_RE.match(kanji) and not kanji.endswith("スル"):
        if "vs" in jp_tags:
            return "Danh từ / する"
        if "n" in jp_tags:
            return "Danh từ"
        if has_noun and has_verb:
            return "Danh từ / する"
        if has_adj_na or "adj-na" in jp_tags:
            return "Tính từ な"
        if has_adj_i or "adj-i" in jp_tags:
            return "Tính từ い"
        if "adv" in jp_tags or "phó từ" in p:
            return "Phó từ"
        if has_verb and not has_noun:
            return "Danh từ / する"
        return "Danh từ"

    # Mixed "danh từ, động từ" from neko/JMdict = Noun / する (or pure Danh từ if JMdict lacks vs)
    if has_noun and has_verb:
        if jp_tags and "n" in jp_tags and "vs" not in jp_tags and not kanji.endswith("する"):
            return "Danh từ"
        return "Danh từ / する"
    if has_adj_i:
        return "Tính từ い"
    if has_adj_na:
        return "Tính từ な"
    if has_verb:
        return "Động từ"
    if has_noun:
        return "Danh từ"
    if "phó từ" in p:
        return "Phó từ"
    if "liên từ" in p:
        return "Liên từ"
    if "đại từ" in p:
        return "Đại từ"
    if "lượng từ" in p or "từ đếm" in p:
        return "Lượng từ"
    if "thán từ" in p:
        return "Thán từ"
    if "cụm" in p:
        return "Cụm từ"
    if "tính từ" in p:
        return "Tính từ"
    return "Từ vựng"


def clean_hv_token(val: str) -> str:
    s = nfc(str(val or "")).strip()
    if not s:
        return ""
    parts = [p.strip().upper() for p in re.split(r"[,•/;]+", s) if p.strip()]
    return parts[0] if parts else ""


def build_hanviet_map(
    existing_n3: list[dict],
    sources_out: dict[str, str] | None = None,
) -> dict[str, str]:
    hv: dict[str, str] = {}

    def _set(ch: str, tok: str, src: str) -> None:
        hv[ch] = tok
        if sources_out is not None:
            sources_out[ch] = src

    # 1. neko_kanji.json (meiiie/hoc-tieng-nhat, MIT)
    raw_nk = json.loads(fetch_bytes(NEKO_KANJI_URL, "neko_kanji.json").decode("utf-8"))
    for ch, meta in raw_nk.items():
        if len(ch) == 1 and ch not in hv:
            hlist = meta.get("hv") or []
            if hlist:
                tok = clean_hv_token(hlist[0])
                if tok:
                    _set(ch, tok, "neko_kanji")
    # 2. KanjiDictVN (trungnt2910/KanjiDictVN, MIT)
    kvn_bytes = fetch_bytes(KANJIDIC_VN_URL, "kanjidic_vn.zip")
    with zipfile.ZipFile(io.BytesIO(kvn_bytes)) as zf:
        for name in sorted(zf.namelist()):
            if not name.startswith("kanji_bank_"):
                continue
            rows = json.loads(zf.read(name).decode("utf-8"))
            for row in rows:
                ch = row[0]
                if len(ch) == 1 and ch not in hv:
                    hv_raw = nfc(row[1] or "").strip()
                    tok = clean_hv_token(hv_raw.split()[0]) if hv_raw else ""
                    if tok:
                        _set(ch, tok, "kanjidic_vn")
    # 3. Curated N3 fallback (KotoJP original, MIT)
    for it in existing_n3:
        k = nfc((it.get("kanji") or "").strip())
        h = clean_hv_token(it.get("hanviet") or "")
        if len(k) == 1 and is_kanji(k) and h and k not in hv:
            _set(k, h, "curated_n3")
    # 4. Curated overrides ALWAYS win! (KotoJP original, MIT)
    for ch, tok in HANVIET_OVERRIDES.items():
        _set(ch, nfc(tok).upper(), "hanviet_overrides")
    return hv


def derive_hv(word: str, hv_map: dict[str, str]) -> str:
    parts = [hv_map[c] for c in word if is_kanji(c) and c in hv_map]
    return nfc(" ".join(parts)).upper()


def make_note(hv: str, pitch: list | None, en_list: list | None, wtype: str, kanji: str = "") -> str:
    """Build a clean, pure-Vietnamese usage note (no EN: dumps, unified 'Hán Việt:' prefix)."""
    tips: list[str] = []
    if hv:
        tips.append(f"Hán Việt: {hv}")
    if isinstance(pitch, list) and pitch:
        p0 = pitch[0]
        if isinstance(p0, int):
            pt = PITCH_TYPE_VI.get(p0, "Nakadaka/Odaka")
            tips.append(f"Trọng âm [{p0}] ({pt})")
        else:
            tips.append(f"Trọng âm [{p0}]")
    if not tips:
        if kanji and KATA_ONLY_RE.match(kanji):
            if wtype == "Danh từ / する":
                tips.append("Từ mượn Katakana · Dùng được với する")
            else:
                tips.append("Từ mượn Katakana")
        else:
            tips.append(WORD_TYPE_USAGE_VI.get(wtype, "Từ vựng thông dụng"))
    return " · ".join(tips)


def classify_theme(meaning_vi: str, en_list: list | None, wtype: str) -> str:
    # Strip parenthetical hints like "(của mình)" so they don't hijack semantic classification.
    vi_clean = re.sub(r"\([^)]*\)", " ", meaning_vi).strip()
    en_text = "; ".join(str(x) for x in (en_list or [])[:2])
    # Strong POS buckets first for pure verbs, adjectives, adverbs, conjunctions, expressions
    if wtype in ("Đại từ", "Thán từ"):
        return "greetings"
    if wtype == "Lượng từ":
        return "numbers"
    if wtype == "Cụm từ":
        return "expressions"
    if wtype == "Phó từ" or wtype == "Liên từ":
        return "adv_conj"

    # Match semantic domain rules against Vietnamese meaning first, then English glosses
    for key, _title, vi_re, _en_re in THEME_RULES:
        if vi_re.search(vi_clean):
            # Don't pull generic verbs like "ăn" out only if unrelated; food/greeting/etc. verbs fit naturally!
            if wtype == "Động từ" and key not in ("food_drink", "clothing_shopping", "travel_transport", "school_edu", "body_health", "emotion_mind", "greetings"):
                continue
            if wtype in ("Tính từ い", "Tính từ な", "Tính từ") and key not in ("emotion_mind", "nature_weather", "food_drink", "body_health"):
                continue
            return key
    for key, _title, _vi_re, en_re in THEME_RULES:
        if en_re.search(en_text):
            if wtype == "Động từ" and key not in ("food_drink", "clothing_shopping", "travel_transport", "school_edu", "body_health", "emotion_mind", "greetings"):
                continue
            if wtype in ("Tính từ い", "Tính từ な", "Tính từ") and key not in ("emotion_mind", "nature_weather", "food_drink", "body_health"):
                continue
            return key

    # Fallback cleanly by POS
    if wtype == "Danh từ / する":
        return "nouns_action"
    if wtype == "Động từ":
        return "verbs"
    if wtype == "Tính từ い":
        return "adj_i"
    if wtype == "Tính từ な":
        return "adj_na"
    if wtype == "Tính từ":
        return "adj_other"
    return "nouns_general"


def split_into_bite_sized_lessons(
    buckets: dict[str, list[dict]],
    level: str,
    target_size: int = 30,
    min_size: int = 16,
    max_size: int = 35,
) -> list[tuple[str, list[dict]]]:
    """
    Convert semantic buckets into balanced bite-sized lessons (~25-35 words each).
    Merges tiny buckets (< min_size) into neighboring fallback themes before splitting.
    Strictly preserves 100% of input entries.
    """
    total_in = sum(len(v) for v in buckets.values())
    working: dict[str, list[dict]] = {k: list(v) for k, v in buckets.items() if v}

    neighbor_map = {
        "greetings": "expressions",
        "expressions": "adv_conj",
        "numbers": "time",
        "places_city": "travel_transport",
        "clothing_shopping": "home_objects",
        "adj_other": "adj_na",
        "adj_na": "adj_i",
        "nouns_action": "nouns_general",
    }

    # Repeatedly fold any bucket smaller than min_size into a neighbor (or largest fallback).
    changed = True
    while changed and len(working) > 1:
        changed = False
        small_keys = [k for k in THEME_ORDER if k in working and len(working[k]) < min_size]
        for k in small_keys:
            if k not in working or len(working[k]) >= min_size:
                continue
            items = working.pop(k)
            nb = neighbor_map.get(k)
            if nb and nb in working and nb != k:
                dest = nb
            elif "nouns_general" in working and k != "nouns_general":
                dest = "nouns_general"
            else:
                dest = min(working.keys(), key=lambda x: len(working[x]))
            working[dest].extend(items)
            changed = True
            break

    lessons: list[tuple[str, list[dict]]] = []
    for k in THEME_ORDER:
        items = working.get(k)
        if not items:
            continue
        items.sort(key=lambda x: (x["hiragana"], x["kanji"]))
        jp_title, vi_title = THEME_DEFAULT_TITLE[k]
        n = len(items)
        if n <= max_size:
            lessons.append((f"{jp_title} ({vi_title} · {level})", items))
            continue
        # Balanced split targeting ~target_size, strictly <= max_size
        parts = max(2, (n + max_size - 1) // max_size)
        while parts > 2 and (n + (parts - 1) - 1) // (parts - 1) <= max_size:
            parts -= 1
        base_q, rem = divmod(n, parts)
        offset = 0
        for p in range(parts):
            sz = base_q + (1 if p < rem else 0)
            chunk = items[offset : offset + sz]
            offset += sz
            lessons.append((f"{jp_title} ({vi_title} · {level} {p + 1}/{parts})", chunk))

    total_out = sum(len(items) for _, items in lessons)
    assert total_out == total_in, f"Lost entries in split_into_bite_sized_lessons: {total_out} != {total_in}"
    return lessons


def build_level_entries(
    level: str,
    lesson_offset: int,
    seen_kanji: set[str],
    seen_ids: set[str],
    hv_map: dict[str, str],
    reading_map: dict[str, str],
    jm_pos_map: dict[str, set[str]],
) -> tuple[list[dict], int]:
    cache_name = f"neko_{level.lower()}.json"
    raw = json.loads(fetch_bytes(NEKO_URLS[level], cache_name).decode("utf-8"))

    buckets: dict[str, list[dict]] = defaultdict(list)
    seq = 0
    for item in raw:
        kanji = nfc((item.get("kanji") or item.get("kana") or "").strip())
        kana = nfc((item.get("kana") or kanji).strip())
        meaning = nfc((item.get("v") or "").strip())
        ex = item.get("example") or {}
        ex_jp = nfc((ex.get("text") or "").strip())
        ex_vi = nfc(((ex.get("translation") or {}).get("text") or "").strip())
        if not kanji or not kana or not meaning or not ex_jp or not ex_vi:
            continue
        if kanji in seen_kanji:
            continue
        seen_kanji.add(kanji)

        # Apply curated fixes for known bad upstream translations & placeholders
        ex_romaji_override: str | None = None
        fix = CURATED_ENTRY_FIXES.get(kanji)
        if fix:
            if "meaning" in fix:
                meaning = fix["meaning"]
            should_replace_ex = (
                ("exampleVi_if_jp" in fix and ex_jp == fix["exampleVi_if_jp"])
                or ("exampleVi_if_contains" in fix and fix["exampleVi_if_contains"] in ex_vi)
            )
            if should_replace_ex:
                if "exampleJp" in fix:
                    ex_jp = fix["exampleJp"]
                if "exampleRomaji" in fix:
                    ex_romaji_override = fix["exampleRomaji"]
                if "exampleVi" in fix:
                    ex_vi = fix["exampleVi"]

        seq += 1
        vid = f"{level.lower()}_{seq:03d}"
        while vid in seen_ids:
            vid = f"{vid}_x"
        seen_ids.add(vid)

        wtype = normalize_word_type(item.get("pos", ""), kanji, kana, jm_pos_map)
        hv = derive_hv(kanji, hv_map)
        romaji = nfc((item.get("romaji") or kana_to_romaji(kana)).strip())
        ex_romaji = ex_romaji_override if ex_romaji_override is not None else furigana_to_romaji(ex, reading_map)
        note = make_note(hv, item.get("pitch"), item.get("en"), wtype, kanji)
        if fix and fix.get("noteSuffix"):
            sfx = fix["noteSuffix"]
            note = f"{note} · {sfx}" if note else sfx
        theme = classify_theme(meaning, item.get("en"), wtype)

        buckets[theme].append({
            "id": vid,
            "lesson": 0,
            "lessonTitle": "",
            "kanji": kanji,
            "hiragana": kana,
            "romaji": romaji,
            "hanviet": hv,
            "meaning": meaning,
            "wordType": wtype,
            "level": level,
            "exampleJp": ex_jp,
            "exampleRomaji": ex_romaji,
            "exampleVi": ex_vi,
            "note": note,
        })

    lessons = split_into_bite_sized_lessons(buckets, level)
    out: list[dict] = []
    for l_idx, (title, items) in enumerate(lessons):
        l_num = lesson_offset + l_idx + 1
        for entry in items:
            entry["lesson"] = l_num
            entry["lessonTitle"] = nfc(title)
            out.append(entry)
    return out, len(lessons)


def verify_vocab_pack(vocab_gz_path: Path) -> int:
    assert vocab_gz_path.exists(), f"Missing {vocab_gz_path}"
    data = json.loads(gzip.decompress(vocab_gz_path.read_bytes()).decode("utf-8"))
    size_kb = vocab_gz_path.stat().st_size / 1024.0

    # 1. Duplicate IDs
    ids = [x.get("id", "") for x in data]
    assert len(ids) == len(set(ids)), "Duplicate vocab IDs detected"
    assert len(data) == 7115, f"Expected 7115 vocab entries, got {len(data)}"

    # 2. Exact 807 N3 IDs preserved
    n3 = [x for x in data if x.get("level") == "N3"]
    assert len(n3) == 807, f"Expected 807 curated N3 entries, got {len(n3)}"
    n3_hash = hashlib.sha256("\n".join(sorted(x["id"] for x in n3)).encode("utf-8")).hexdigest()
    assert n3_hash == EXPECTED_N3_IDS_SHA256, f"N3 IDs hash mismatch: {n3_hash}"

    # 3. 0 NFD strings
    nfd_count, nfd_samples = count_nfd_strings(data)
    assert nfd_count == 0, f"Found {nfd_count} NFD strings in vocab_data: {nfd_samples}"

    # 4. 0 pure Katakana nouns tagged as "Động từ"
    kata_verbs = [x["kanji"] for x in data if KATA_ONLY_RE.match(x["kanji"]) and x.get("wordType") == "Động từ"]
    assert not kata_verbs, f"Pure Katakana nouns tagged 'Động từ': {kata_verbs[:10]}"

    # 5. Hán Việt accuracy checks
    by_kanji = {x["kanji"]: x for x in data}
    hv_checks = {
        "会社": "HỘI XÃ",
        "社会": "XÃ HỘI",
        "会議室": "HỘI NGHỊ THẤT",
        "会う": "HỘI",
    }
    for word, expected in hv_checks.items():
        assert word in by_kanji, f"Missing check word {word}"
        actual = by_kanji[word]["hanviet"]
        assert actual == expected, f"Hán Việt mismatch for {word}: got {actual!r}, expected {expected!r}"

    # 6. Known bad translation & Ateji fixes
    aiso = by_kanji.get("愛想")
    assert aiso and "tính tiền" in aiso["exampleVi"].lower(), f"Bad 愛想 exampleVi: {aiso}"
    minus = by_kanji.get("マイナス")
    assert minus and "âm 6 độ" in minus["exampleVi"].lower(), f"Bad マイナス exampleVi: {minus}"
    assert minus["wordType"] != "Động từ", f"Bad マイナス wordType: {minus['wordType']}"
    udon = by_kanji.get("饂飩")
    assert udon and udon["hiragana"] == "うどん" and "ateji" in udon["note"].lower(), f"Bad 饂飩 Ateji note: {udon}"
    assert "đầu tư" in by_kanji["投入"]["meaning"].lower(), f"Bad 投入 meaning: {by_kanji['投入']}"

    # 6b. 0 mojibake across all string fields
    mojibake = [
        (x["id"], x["kanji"], fld, x[fld])
        for x in data
        for fld in ("meaning", "exampleVi", "note")
        if MOJIBAKE_RE.search(x.get(fld) or "")
    ]
    assert not mojibake, f"Mojibake found in vocab_data: {mojibake[:10]}"

    # 6c. 0 placeholder examples, 0 raw "EN:" dumps, 0 "HV:" prefix (unified "Hán Việt:")
    placeholders = [x["id"] for x in data if "Đây là câu ví dụ" in (x.get("exampleVi") or "")]
    assert not placeholders, f"Placeholder exampleVi found: {placeholders[:10]}"
    en_notes = [x["id"] for x in data if "EN:" in (x.get("note") or "")]
    assert not en_notes, f"Raw 'EN:' found in note: {en_notes[:10]}"
    hv_prefix_notes = [x["id"] for x in data if re.search(r"(?<!\w)HV:", x.get("note") or "")]
    assert not hv_prefix_notes, f"Inconsistent 'HV:' prefix found in note: {hv_prefix_notes[:10]}"
    generic_n3_notes = [
        x["id"] for x in n3
        if any(p in (x.get("note") or "") for p in (
            "Học cùng câu ví dụ để nhớ cách dùng tự nhiên",
            "Từ gợi cảm/gợi hình: chú ý cảm giác",
            "Từ mượn Katakana quen thuộc trong công nghệ",
            "Động từ ghép rất hay gặp trong hội thoại hàng ngày",
        ))
    ]
    assert not generic_n3_notes, f"Generic boilerplate N3 notes remain: {generic_n3_notes[:10]}"
    soku = by_kanji.get("即する")
    assert soku and "Đây là câu ví dụ" not in soku["exampleVi"] and "thực tế" in soku["exampleVi"].lower(), f"Bad 即する example: {soku}"

    # 7. Contiguous lesson ordering N5 -> N4 -> N3 -> N2 -> N1 & bite-sized non-N3 lessons
    all_lessons = sorted({int(x["lesson"]) for x in data})
    assert all_lessons == list(range(1, len(all_lessons) + 1)), "Lesson numbers are not contiguous 1..N"
    assert len(all_lessons) == 238, f"Expected 238 lessons, got {len(all_lessons)}"

    # 7b. 100% bilingual JP (VI) lessonTitle across all 238 lessons
    lesson_titles = {int(x["lesson"]): x.get("lessonTitle", "") for x in data}
    bad_titles = [
        (lid, t) for lid, t in sorted(lesson_titles.items())
        if not BILINGUAL_TITLE_RE.match(t)
    ]
    assert not bad_titles, f"Non-bilingual lessonTitle values ({len(bad_titles)}): {bad_titles[:10]}"

    print(f"[VERIFY] vocab_data.json.gz: {len(data)} entries, {len(all_lessons)} lessons ({size_kb:.1f} KB)")
    prev_max = 0
    for lvl in ("N5", "N4", "N3", "N2", "N1"):
        items = [x for x in data if x.get("level") == lvl]
        lc = Counter(int(x["lesson"]) for x in items)
        l_min, l_max = min(lc), max(lc)
        assert l_min == prev_max + 1, f"{lvl} lesson range not contiguous after {prev_max}: starts at {l_min}"
        prev_max = l_max
        sz_min, sz_max = min(lc.values()), max(lc.values())
        with_rom = sum(1 for x in items if (x.get("exampleRomaji") or "").strip())
        rom_pct = 100.0 * with_rom / max(1, len(items))
        print(f"  {lvl}: {len(items)} words, {len(lc)} lessons ({l_min}..{l_max}), min/max={sz_min}/{sz_max}, exRomaji={with_rom}/{len(items)} ({rom_pct:.1f}%)")
        if lvl != "N3":
            assert sz_max <= 38, f"{lvl} has oversized lesson with {sz_max} words"
        else:
            assert len(lc) == 20, f"Expected 20 curated N3 lessons, got {len(lc)}"
        assert with_rom == len(items), f"{lvl} exampleRomaji coverage {with_rom}/{len(items)} < 100%"

    # 8. Zero leaked Kanji in exampleRomaji
    leaked = [x["id"] for x in data if any(is_kanji(c) for c in (x.get("exampleRomaji") or ""))]
    assert not leaked, f"Kanji leaked into exampleRomaji: {leaked[:5]}"

    # 9. SHA-256 provenance sidecar verification
    prov_path = Path(f"{vocab_gz_path}.provenance.json")
    assert prov_path.exists(), f"Missing provenance sidecar: {prov_path}"
    prov = json.loads(prov_path.read_text("utf-8"))
    actual_sha = hashlib.sha256(vocab_gz_path.read_bytes()).hexdigest()
    assert prov.get("packSha256") == actual_sha, (
        f"Provenance SHA-256 mismatch: sidecar={prov.get('packSha256')}, actual={actual_sha}"
    )
    assert prov.get("entryCount") == len(data), f"Provenance entryCount mismatch: {prov.get('entryCount')} != {len(data)}"

    print(
        "[VERIFY] 0 NFD, 0 dup IDs, 807 N3 IDs SHA256 OK, 0 Katakana 'Động từ', "
        "0 placeholder exampleVi, 0 'EN:', 0 'HV:', 238/238 bilingual JP (VI) titles, "
        f"7115/7115 exRomaji (100%), provenance SHA256={actual_sha[:12]}... OK!"
    )
    print("[OK] Curriculum vocab pack verified!")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Build KotoJP JLPT N5-N1 vocab pack (data/vocab_data.json.gz)")
    parser.add_argument("--verify", action="store_true", help="Only verify existing data/vocab_data.json.gz")
    args = parser.parse_args()

    vocab_gz_path = DATA_DIR / "vocab_data.json.gz"
    if args.verify:
        return verify_vocab_pack(vocab_gz_path)

    if not vocab_gz_path.exists():
        raise FileNotFoundError(f"Canonical dataset not found: {vocab_gz_path}")
    existing = json.loads(gzip.decompress(vocab_gz_path.read_bytes()).decode("utf-8-sig"))

    # Preserve ONLY the original 807 curated N3 entries (idempotent re-run!)
    curated_n3 = [x for x in existing if x.get("level") == "N3"]
    assert len(curated_n3) == 807, f"Expected 807 curated N3 entries, got {len(curated_n3)}"
    orig_n3_hash = hashlib.sha256("\n".join(sorted(x["id"] for x in curated_n3)).encode("utf-8")).hexdigest()
    assert orig_n3_hash == EXPECTED_N3_IDS_SHA256, f"Original N3 IDs hash mismatch: {orig_n3_hash}"

    jm_read, jm_pos_map = load_jmdict_index()
    reading_map = build_reading_map(jm_read)
    hv_sources: dict[str, str] = {}
    hv_map = build_hanviet_map(curated_n3, sources_out=hv_sources)
    seen_kanji = {nfc(x["kanji"].strip()) for x in curated_n3}
    seen_ids = {nfc(x["id"].strip()) for x in curated_n3}

    offset = 0
    n5_entries, n5_lessons = build_level_entries("N5", offset, seen_kanji, seen_ids, hv_map, reading_map, jm_pos_map)
    offset += n5_lessons
    n4_entries, n4_lessons = build_level_entries("N4", offset, seen_kanji, seen_ids, hv_map, reading_map, jm_pos_map)
    offset += n4_lessons

    # Shift original curated N3 lessons immediately after N4, preserving EXACT original IDs & titles
    old_lessons = sorted({int(x["lesson"]) for x in curated_n3})
    assert len(old_lessons) == 20, f"Expected 20 N3 lessons, got {len(old_lessons)}"
    lesson_remap = {old: offset + 1 + i for i, old in enumerate(old_lessons)}
    n3_entries = []
    for x in curated_n3:
        y = dict(x)
        y["lesson"] = lesson_remap[int(x["lesson"])]
        # Re-normalize Hán Việt and apply clean-room N3 note/HV fixes (IDs strictly untouched!)
        n3_fix = CURATED_N3_FIXES.get(y["id"])
        if n3_fix:
            for fld, val in n3_fix.items():
                y[fld] = nfc(val)
        if y.get("hanviet"):
            y["hanviet"] = nfc(y["hanviet"]).upper()
        n3_entries.append(y)
    offset += 20

    n2_entries, n2_lessons = build_level_entries("N2", offset, seen_kanji, seen_ids, hv_map, reading_map, jm_pos_map)
    offset += n2_lessons
    n1_entries, n1_lessons = build_level_entries("N1", offset, seen_kanji, seen_ids, hv_map, reading_map, jm_pos_map)
    offset += n1_lessons

    combined = n5_entries + n4_entries + n3_entries + n2_entries + n1_entries
    combined.sort(key=lambda x: (int(x["lesson"]), x["id"]))
    combined = nfc_deep(combined)

    raw_bytes = json.dumps(combined, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    compressed = gzip.compress(raw_bytes, compresslevel=9, mtime=0)
    vocab_gz_path.write_bytes(compressed)
    pack_sha = hashlib.sha256(compressed).hexdigest()

    entry_src_counts: dict[str, int] = {"curated_n3": len(n3_entries), "meiiie/Tatoeba": len(combined) - len(n3_entries)}
    hv_used_counts: Counter[str] = Counter()
    for x in combined:
        k = str(x.get("kanji") or "")
        for c in k:
            if is_kanji(c) and c in hv_sources:
                hv_used_counts[hv_sources[c]] += 1
    hv_map_counts: Counter[str] = Counter(hv_sources.values())
    prov_meta = {
        "strictOpenLicense": True,
        "packSha256": pack_sha,
        "entryCount": len(combined),
        "entries": entry_src_counts,
        "hanvietMap": dict(sorted(hv_map_counts.items())),
        "hanvietCharRefs": dict(sorted(hv_used_counts.items())),
    }
    prov_path = Path(f"{vocab_gz_path}.provenance.json")
    prov_path.write_text(json.dumps(prov_meta, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    print(f"Wrote {vocab_gz_path} ({len(compressed) / 1024:.1f} KB gz, {len(raw_bytes) / 1024:.1f} KB raw, {offset} lessons)")
    print(f"Wrote {prov_path} (sha256={pack_sha[:12]}...)")
    return verify_vocab_pack(vocab_gz_path)


if __name__ == "__main__":
    raise SystemExit(main())
