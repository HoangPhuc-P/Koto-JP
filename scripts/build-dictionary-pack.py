#!/usr/bin/env python3
"""
Build KotoJP offline Vietnamese dictionary & Jōyō Kanji packs (100% reproducible, CI-clean):
  1. data/dict_core.json.gz  (23,000 high-frequency N5–N1 words with real Vietnamese meanings)
  2. data/kanji_joyo.json.gz (2,136 Jōyō Kanji with Hán Việt, Vietnamese meanings, Vietnamese radicals)

Open-license sources (documented in THIRD_PARTY_NOTICES.md):
  - KotoJP clean-room overlay data/cleanroom_vi_overrides.json.gz (14,176 entries, MIT)
  - KotoJP expanded data/vocab_data.json.gz (7,115 N5-N1 entries, 100% JP/VI examples, MIT)
  - meiiie/hoc-tieng-nhat (N5–N1 Vietnamese glosses + Tatoeba CC BY 2.0 FR JP/VI examples, MIT)
  - EDRDG JMdict (simplified common) — CC-BY-SA 4.0
  - KANJIDIC2 / davidluzgouveia kanji-data — CC-BY-SA 4.0
  - KanjiVG stroke order paths — CC-BY-SA 3.0
  - orme-jp/jlpt-kanji (Vietnamese Kanji meanings) — CC-BY-SA 4.0
  - trungnt2910/KanjiDictVN (Hán Nôm Kanji glosses & Hán Việt) — MIT
  - Kanjium pitch accent data — CC-BY-SA 4.0
  - elzup/jlpt-word-list (N5–N1 tags) — MIT
"""

from __future__ import annotations

import argparse
import csv
import gzip
import hashlib
import io
import json
import re
import sys
import tarfile
import unicodedata
import urllib.request

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8", errors="replace")
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA_DIR = ROOT / "data"
CACHE_DIR = ROOT / "scripts" / ".dict_cache"

JMDICT_LATEST_API = "https://api.github.com/repos/scriptin/jmdict-simplified/releases/latest"
KANJI_JOUYOU_URL = "https://raw.githubusercontent.com/davidluzgouveia/kanji-data/master/kanji-jouyou.json"
KANJIUM_ACCENTS_URL = "https://raw.githubusercontent.com/mifunetoshiro/kanjium/master/data/source_files/raw/accents.txt"
NEKO_BASE_URL = "https://raw.githubusercontent.com/meiiie/hoc-tieng-nhat/main/data"
ORME_KANJI_URL = "https://raw.githubusercontent.com/orme-jp/jlpt-kanji/main/jlpt-kanji.json"
KANJIDIC_VN_URL = "https://github.com/trungnt2910/KanjiDictVN/releases/download/trungnt2910.hannom.20251225-154650.kanjidic2.2025-345/KANJIDIC_vietnamese.zip"
KANJIVG_URL = "https://github.com/KanjiVG/kanjivg/releases/download/r20260714/kanjivg-20260714.xml.gz"
JLPT_CSV_URLS = {
    "N5": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n5.csv",
    "N4": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n4.csv",
    "N3": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n3.csv",
    "N2": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n2.csv",
    "N1": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n1.csv",
}

MAX_DICT_ENTRIES = 23_000
MAX_FETCH_BYTES = 64 * 1024 * 1024
MAX_TAR_EXTRACT_BYTES = 128 * 1024 * 1024
MAX_GZIP_EXTRACT_BYTES = 128 * 1024 * 1024
CLEANROOM_PROVENANCE = "kotojp-cleanroom"
FORBIDDEN_STRICT_PROVENANCE = frozenset({
    "jdict",
    "javidic",
    "javidic_direct",
    "hanviet-fallback",
    "hanviet.json",
    "vanvuvuong",
})
ALLOWED_STRICT_PROVENANCE = frozenset({
    CLEANROOM_PROVENANCE,
    "vocab_data",
    "grammar_n5_n1",
    "reading_n5_n1",
    "meiiie/Tatoeba",
    "jmdict-en-only",
    "none",
    "neko_kanji",
    "kanjidic_vn",
    "orme-jp",
    "kanjivg",
    "hanviet_overrides",
})

KATA_ONLY_RE = re.compile(r"^[\u30A0-\u30FFー・]+$")
MOJIBAKE_RE = re.compile(r"[a-zà-ỹA-ZÀ-Ỹ]\?[a-zà-ỹA-ZÀ-Ỹ]|\?\?|\ufffd")
PLACEHOLDER_EXAMPLE_SUBSTRINGS = (
    "Đây là câu ví dụ",
    "câu ví dụ sát với cuộc",
    "日常生活に即した例文ですね",
)
VALID_JLPT_LEVELS = frozenset({"N5", "N4", "N3", "N2", "N1"})

# Curated Hán Việt overrides (identical across build-vocab-curriculum.py and build-dictionary-pack.py).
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

CURATED_DICT_FIXES: dict[str, dict[str, str]] = {
    "愚図愚図": {
        "meaningVi": "lề mề; chậm chạp; chần chừ",
        "wordType": "Phó từ",
    },
    "福岡": {"meaningVi": "Fukuoka (thành phố, tỉnh của Nhật Bản)"},
    "神戸": {"meaningVi": "Kobe (thành phố thuộc tỉnh Hyogo)"},
    "横浜": {"meaningVi": "Yokohama (thành phố thuộc tỉnh Kanagawa)"},
    "仙台": {"meaningVi": "Sendai (thành phố thuộc tỉnh Miyagi)"},
    "千葉": {"meaningVi": "Chiba (thành phố, tỉnh của Nhật Bản)"},
    "静岡": {"meaningVi": "Shizuoka (thành phố, tỉnh của Nhật Bản)"},
    "長崎": {"meaningVi": "Nagasaki (thành phố, tỉnh của Nhật Bản)"},
    "大阪": {"meaningVi": "Osaka (thành phố, tỉnh của Nhật Bản)"},
    "川崎": {"meaningVi": "Kawasaki (thành phố thuộc tỉnh Kanagawa)"},
    "浜松": {"meaningVi": "Hamamatsu (thành phố thuộc tỉnh Shizuoka)"},
    "新潟": {"meaningVi": "Niigata (thành phố, tỉnh của Nhật Bản)"},
    "越後": {"meaningVi": "Echigo (tên tỉnh cũ nay thuộc tỉnh Niigata)"},
    "県営": {"meaningVi": "do tỉnh quản lý; thuộc cấp tỉnh"},
    "県下": {"meaningVi": "toàn tỉnh; trong phạm vi tỉnh"},
    "県議": {"meaningVi": "nghị viên hội đồng tỉnh"},
    "県警": {"meaningVi": "cảnh sát tỉnh"},
    "県知事": {"meaningVi": "thống đốc tỉnh"},
    "県外": {"meaningVi": "ngoài tỉnh"},
    "町長": {"meaningVi": "thị trưởng thị trấn; trưởng thị trấn"},
    "村長": {"meaningVi": "trưởng làng; xã trưởng"},
    "区長": {"meaningVi": "quận trưởng; trưởng khu"},
    "綺麗": {"meaningVi": "đẹp; sạch sẽ; gọn gàng"},
    "仰る": {"meaningVi": "nói; bảo (tôn kính ngữ)"},
    "引きこもり": {"meaningVi": "người rút lui khỏi xã hội; sống khép kín ở nhà"},
    "パブリック": {"meaningVi": "công cộng; công khai; đại chúng"},
    "総理": {"meaningVi": "thủ tướng; người đứng đầu nội các"},
    "投入": {"meaningVi": "đầu tư; rót vào; ném vào; bỏ vào"},
    "所謂": {"meaningVi": "cái gọi là; cái được gọi là"},
    "饂飩": {"meaningVi": "mì udon (mì sợi to Nhật Bản; Ateji của うどん)"},
    "にも関わらず": {"meaningVi": "mặc dù; bất chấp; tuy nhiên"},
    "絶好調": {"meaningVi": "phong độ đỉnh cao; rất thuận lợi"},
    "経験豊富": {"meaningVi": "giàu kinh nghiệm; dày dạn"},
    "ナイスバディ": {"meaningVi": "thân hình đẹp; vóc dáng cân đối"},
    "入店": {"meaningVi": "vào cửa hàng; vào quán; bắt đầu làm việc tại quán"},
    "この外": {"meaningVi": "ngoài ra; bên cạnh đó"},
    "二度と": {"meaningVi": "không bao giờ nữa (đi với phủ định)"},
    "対中": {"meaningVi": "liên quan tới Trung Quốc; đối với Trung Quốc"},
    "クラブ活動": {"meaningVi": "hoạt động câu lạc bộ (ở trường học)"},
    "メモ帳": {"meaningVi": "sổ ghi chú; sổ tay nhỏ"},
    "テルアビブ": {"meaningVi": "Tel Aviv (thành phố ở Israel)"},
    "ニューハンプシャー": {"meaningVi": "New Hampshire (bang của Hoa Kỳ)"},
    "ミューズ": {"meaningVi": "nàng thơ; nguồn cảm hứng sáng tạo"},
    "そう言う": {"meaningVi": "như vậy; kiểu đó; loại như thế"},
    "それより": {"meaningVi": "hơn nữa; ngoài ra; gác chuyện đó sang bên"},
    "ユーズド": {"meaningVi": "đã qua sử dụng; đồ cũ"},
    "スノーボード": {"meaningVi": "ván trượt tuyết; môn trượt ván tuyết"},
    "だてらに": {"meaningVi": "không xứng với tư cách; dù chỉ là"},
    "いつも通り": {"meaningVi": "như mọi khi; như thường lệ"},
    "世界遺産": {"meaningVi": "Di sản Thế giới"},
    "ひょっとして": {"meaningVi": "biết đâu chừng; có khi nào"},
    "誰にでも": {"meaningVi": "bất kỳ ai; với ai cũng"},
    "となったら": {"meaningVi": "khi đã tới mức; nếu rơi vào tình huống"},
    "早期治療": {"meaningVi": "điều trị sớm"},
    "日本社会": {"meaningVi": "xã hội Nhật Bản"},
    "電子部品": {"meaningVi": "linh kiện điện tử"},
    "解決方法": {"meaningVi": "cách giải quyết; giải pháp"},
    "時は金なり": {"meaningVi": "thời gian là vàng bạc"},
    "ウェブログ": {"meaningVi": "nhật ký mạng; blog"},
    "ウェブページ": {"meaningVi": "trang web"},
    "テレビ番組": {"meaningVi": "chương trình truyền hình"},
    "ご褒美": {"meaningVi": "phần thưởng; sự khích lệ"},
    "予期せぬ": {"meaningVi": "ngoài dự kiến; không lường trước"},
    "容赦なく": {"meaningVi": "không thương tiếc; không khoan nhượng"},
    "いい加減にしろ": {"meaningVi": "đủ rồi đấy; vừa phải thôi"},
    "知らないうちに": {"meaningVi": "lúc nào không hay; không hề hay biết"},
    "お小遣い": {"meaningVi": "tiền tiêu vặt"},
    "ＤＶＤプレーヤー": {"meaningVi": "đầu phát DVD"},
    "観光スポット": {"meaningVi": "điểm tham quan du lịch"},
    "塩化": {"meaningVi": "sự clo hóa; clorua"},
    "排出": {"meaningVi": "thải ra; xả ra; phát thải"},
    "分乗": {"meaningVi": "chia nhau đi nhiều xe"},
    "裁定": {"meaningVi": "phán quyết; quyết định; trọng tài"},
    "先駆け": {"meaningVi": "người tiên phong; bước mở đầu"},
    "見切り発車": {"meaningVi": "khởi hành sớm khi chưa chuẩn bị xong"},
    "連作": {"meaningVi": "canh tác liên tiếp cùng một loại cây"},
    "民営化": {"meaningVi": "tư nhân hóa"},
    "美白": {"meaningVi": "làm trắng da; làn da trắng đẹp"},
    "頁": {"meaningVi": "trang (sách, tài liệu)"},
    "にぎり寿司": {"meaningVi": "sushi nắm (cơm trộn giấm đặt hải sản tươi)"},
    "一位": {"meaningVi": "hạng nhất; vị trí đầu tiên"},
    "一着": {"meaningVi": "về nhất; một bộ quần áo"},
    "一年生": {"meaningVi": "học sinh năm nhất; người mới bắt đầu"},
    "一分": {"meaningVi": "một phần mười; một phần trăm; một phút"},
    "英文学": {"meaningVi": "văn học Anh"},
    "屋台": {"meaningVi": "quầy hàng rong; xe đẩy bán đồ ăn"},
    "音質": {"meaningVi": "chất lượng âm thanh"},
    "窮状": {"meaningVi": "cảnh khốn khó; tình trạng túng quẫn"},
    "航法": {"meaningVi": "hàng hải; phương pháp điều hướng"},
    "左前": {"meaningVi": "vạt trái đè vạt phải (khi mặc kimono); sa sút"},
    "仕切り": {"meaningVi": "vách ngăn; sự phân chia"},
    "事務局": {"meaningVi": "ban thư ký; văn phòng điều hành"},
    "次点": {"meaningVi": "á quân; người về nhì"},
    "浄土": {"meaningVi": "tịnh độ; cõi cực lạc"},
    "色気": {"meaningVi": "vẻ quyến rũ; sắc thái"},
    "生後": {"meaningVi": "sau khi sinh"},
    "送り": {"meaningVi": "sự tiễn đưa; gửi đi; tang lễ"},
    "打ち込み": {"meaningVi": "sự đóng vào; sự nhập liệu; sự hết mình"},
    "つま先": {"meaningVi": "đầu ngón chân; mũi giày"},
    "二塁": {"meaningVi": "chốt hai (bóng chày)"},
    "反体制": {"meaningVi": "chống lại chế độ; phản thể chế"},
    "目つき": {"meaningVi": "ánh mắt; vẻ mặt qua đôi mắt"},
    "与野党": {"meaningVi": "đảng cầm quyền và đảng đối lập"},
    "同人": {"meaningVi": "nhóm đồng nhân; cùng một người"},
    "余人": {"meaningVi": "những người khác"},
    "三十日": {"meaningVi": "ngày cuối tháng; ngày 30"},
    "書記局": {"meaningVi": "ban bí thư"},
    "端末機": {"meaningVi": "máy đầu cuối; thiết bị đầu cuối"},
    "症例": {"meaningVi": "ca bệnh; trường hợp lâm sàng"},
    "物価指数": {"meaningVi": "chỉ số giá cả"},
    "買い付け": {"meaningVi": "sự thu mua số lượng lớn"},
    "衣料品": {"meaningVi": "quần áo; hàng may mặc"},
    "経験値": {"meaningVi": "điểm kinh nghiệm; mức độ kinh nghiệm"},
    "ニューフェイス": {"meaningVi": "gương mặt mới; tân binh"},
    "立会い": {"meaningVi": "sự chứng kiến; sự có mặt giám sát"},
    "街づくり": {"meaningVi": "quy hoạch và phát triển đô thị"},
    "士": {"meaningVi": "chuyên gia; sĩ; người có chứng chỉ hành nghề"},
    "お店": {"meaningVi": "cửa hàng; tiệm"},
    "人工": {"meaningVi": "nhân tạo; do con người làm ra"},
    "メールアドレス": {"meaningVi": "địa chỉ email"},
    "ぺこぺこ": {"meaningVi": "đói cồn cào; cúi gập người liên tục"},
}

CSV_CORRUPT_RE = re.compile(r'","|";\s*"|"\s*,\s*"')
STAR_POS_RE = re.compile(r"^\*[a-zA-Z0-9\-]+")

_MT_SUBS: list[tuple[re.Pattern[str], str]] = [
    (re.compile(r"\bchức quận trưởng\b", re.I), "tỉnh"),
    (re.compile(r"\bnơi làm việc của quận trưởng\b", re.I), "cơ quan cấp tỉnh"),
    (re.compile(r"\bhội đồng quận trưởng\b", re.I), "hội đồng tỉnh"),
    (re.compile(r"\bcảnh sát quận trưởng\b", re.I), "cảnh sát tỉnh"),
    (re.compile(r"\bquận trưởng\b", re.I), "thống đốc tỉnh"),
    (re.compile(r"\bmột loại của\s+", re.I), "một loại "),
    (re.compile(r"\bmột thứ của\s+", re.I), "một thứ "),
    (re.compile(r"\bsự của\s+", re.I), "sự "),
    (re.compile(r"\bgiỏ rác\b", re.I), "sạch sẽ"),
    (re.compile(r"\brời bỏ tới nước\b", re.I), "rút khỏi xã hội"),
    (re.compile(r"\btới lời nói\b", re.I), "nói"),
    (re.compile(r"\bngười mà rút từ xã hội\b", re.I), "người rút lui khỏi xã hội"),
    (re.compile(r"\bngười mà giới thiệu\b", re.I), "người giới thiệu"),
    (re.compile(r"\s+([;,])"), r"\1"),
    (re.compile(r"([;,]){2,}"), r"\1"),
    (re.compile(r"\s{2,}"), " "),
]


def _pick_better_case(existing: str, candidate: str) -> str:
    """Prefer cleaner lowercase Vietnamese casing over stray title/upper case when duplicates collide."""
    if existing.isupper() and not candidate.isupper():
        return candidate
    if existing[:1].isupper() and not candidate[:1].isupper() and len(existing) > 1 and not existing[1:2].isupper():
        return candidate
    return existing


def clean_meaning_vi(text: str, meaning_en: str = "") -> str:
    """Normalize, strip MT/CSV artifacts, and deduplicate glosses case-insensitively across ; and ,."""
    s = nfc(str(text or "")).strip()
    if not s:
        return ""
    # Strip wrapping stray quotes
    s = s.strip('"').strip()
    # Apply systematic MT fixes
    for pat, repl in _MT_SUBS:
        s = pat.sub(repl, s)

    # Split into semicolon clauses, drop corrupt segments, and deduplicate case-insensitively
    kept_clauses: list[str] = []
    seen_low: dict[str, int] = {}
    for raw_clause in s.split(";"):
        c = raw_clause.strip().strip('"').strip()
        if not c:
            continue
        if STAR_POS_RE.match(c) or CSV_CORRUPT_RE.search(c):
            continue
        if is_likely_english_gloss(c, meaning_en) or MOJIBAKE_RE.search(c):
            continue
        # Deduplicate comma-separated sub-glosses within the clause as well
        sub_out: list[str] = []
        for raw_sub in c.split(","):
            sub = raw_sub.strip()
            if not sub:
                continue
            low = sub.lower()
            if low in seen_low:
                idx = seen_low[low]
                # Check if already present in kept_clauses directly
                if idx >= 0 and idx < len(kept_clauses) and kept_clauses[idx].lower() == low:
                    kept_clauses[idx] = _pick_better_case(kept_clauses[idx], sub)
                continue
            seen_low[low] = -1
            sub_out.append(sub)
        if not sub_out:
            continue
        joined = ", ".join(sub_out)
        jlow = joined.lower()
        if jlow in seen_low and seen_low[jlow] >= 0:
            idx = seen_low[jlow]
            kept_clauses[idx] = _pick_better_case(kept_clauses[idx], joined)
            continue
        seen_low[jlow] = len(kept_clauses)
        kept_clauses.append(joined)

    if not kept_clauses:
        return ""
    res = "; ".join(kept_clauses)
    res = re.sub(r"\s*;\s*", "; ", res).strip(" ;,")
    # Drop unmatched trailing ellipsis damage if truncated
    if len(res) > 150:
        parts = kept_clauses[:]
        while parts and len("; ".join(parts)) > 148:
            parts.pop()
        res = "; ".join(parts) if parts else res[:145].rstrip(" ;,") + "..."
    return nfc(res)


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


def clean_hv_token(val: str) -> str:
    s = nfc(str(val or "")).strip()
    if not s:
        return ""
    parts = [p.strip().upper() for p in re.split(r"[,•/;]+", s) if p.strip()]
    return parts[0] if parts else ""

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

POS_VI_LABELS = {
    "v1": "Động từ nhóm 2",
    "v1-s": "Động từ nhóm 2",
    "v5u": "Động từ nhóm 1",
    "v5k": "Động từ nhóm 1",
    "v5k-s": "Động từ nhóm 1",
    "v5g": "Động từ nhóm 1",
    "v5s": "Động từ nhóm 1",
    "v5t": "Động từ nhóm 1",
    "v5n": "Động từ nhóm 1",
    "v5b": "Động từ nhóm 1",
    "v5m": "Động từ nhóm 1",
    "v5r": "Động từ nhóm 1",
    "v5r-i": "Động từ nhóm 1",
    "vs": "Danh từ / する",
    "vs-i": "Động từ nhóm 3",
    "vs-s": "Động từ nhóm 3",
    "vk": "Động từ nhóm 3",
    "adj-i": "Tính từ い",
    "adj-ix": "Tính từ い",
    "adj-na": "Tính từ な",
    "adj-no": "Tính từ の",
    "n": "Danh từ",
    "adv": "Phó từ",
    "conj": "Liên từ",
    "prt": "Trợ từ",
    "exp": "Cụm từ",
    "int": "Thán từ",
    "pn": "Đại từ",
    "num": "Số từ",
    "ctr": "Lượng từ",
}

LANG_NAMES_VI = {
    "eng": "Anh",
    "fre": "Pháp",
    "ger": "Đức",
    "por": "Bồ Đào Nha",
    "dut": "Hà Lan",
    "ita": "Ý",
    "spa": "Tây Ban Nha",
    "rus": "Nga",
    "kor": "Hàn",
    "chi": "Trung",
    "lat": "Latin",
    "gre": "Hy Lạp",
}

# English WaniKani/Kangxi radical names -> clean Vietnamese labels
RADICAL_VI_MAP = {
    "Ground": "Nhất (一)",
    "Stick": "Cổn (丨)",
    "Drop": "Chủ (丶)",
    "Slide": "Phiệt (丿)",
    "Barb": "Quyết (亅)",
    "Two": "Nhị (二)",
    "Lid": "Đầu (亠)",
    "Person": "Nhân (人)",
    "Leader": "Nhân đứng (亻)",
    "Legs": "Nhi (儿)",
    "Enter": "Nhập (入)",
    "Fins": "Bát (八)",
    "Down Box": "Quynh (冂)",
    "Forehead": "Mịch (冖)",
    "Ice": "Băng (冫)",
    "Table": "Kỷ (几)",
    "Mouth": "Khẩu (口)",
    "Enclosure": "Vi (囗)",
    "Dirt": "Thổ (土)",
    "Cross": "Thập (十)",
    "Toe": "Bốc (卜)",
    "Seal": "Tiết (卩)",
    "Cliff": "Hán (厂)",
    "Private": "Tư (厶)",
    "Stool": "Hựu (又)",
    "Big": "Đại (大)",
    "Woman": "Nữ (女)",
    "Child": "Tử (子)",
    "Roof": "Miên (宀)",
    "Measurement": "Thốn (寸)",
    "Small": "Tiểu (小)",
    "Mountain": "Sơn (山)",
    "River": "Xuyên (川)",
    "Construction": "Công (工)",
    "Oneself": "Kỷ (己)",
    "Towel": "Cân (巾)",
    "Dry": "Can (干)",
    "Poop": "Yêu (幺)",
    "Canopy": "Nghiễm (广)",
    "Bow": "Cung (弓)",
    "Heart": "Tâm (心)",
    "Soul": "Tâm đứng (忄)",
    "Hand": "Thủ (手)",
    "Fingers": "Thủ (扌)",
    "Sun": "Nhật (日)",
    "Moon": "Nguyệt (月)",
    "Tree": "Mộc (木)",
    "Water": "Thủy (水)",
    "Tsunami": "Thủy (氵)",
    "Fire": "Hỏa (火)",
    "Boil": "Hỏa (灬)",
    "Dog": "Khuyển (犬)",
    "Animal": "Khuyển (犭)",
    "King": "Vương (王)",
    "Power": "Lực (力)",
    "Sword": "Đao (刀)",
    "Knife": "Đao (刂)",
    "Rice": "Mễ (米)",
    "Gold": "Kim (金)",
    "Thread": "Mịch (糸)",
    "Grass": "Thảo (艹)",
    "Bamboo": "Trúc (竹)",
    "Rain": "Vũ (雨)",
    "Gate": "Môn (門)",
    "Eye": "Mục (目)",
    "Ear": "Nhĩ (耳)",
    "Foot": "Túc (足)",
    "Car": "Xa (車)",
    "Eat": "Thực (食)",
    "Drink": "Thực (飠)",
    "Horse": "Mã (馬)",
    "Fish": "Ngư (魚)",
    "Bird": "Điểu (鳥)",
    "Stone": "Thạch (石)",
    "Paper": "Mịch (糸)",
    "Say": "Ngôn (言)",
    "Book": "Thư (書)",
    "Shellfish": "Bối (貝)",
    "Field": "Điền (田)",
    "White": "Bạch (白)",
    "Stand": "Lập (立)",
    "Hole": "Huyệt (穴)",
    "Sick": "Nạch (疒)",
    "Flowers": "Thảo (艹)",
    "Snow": "Vũ (雨)",
    "Wind": "Phong (風)",
    "Roof": "Miên (宀)",
    "Leader": "Nhân (亻)",
    "Building": "Phụ (阝)",
    "Hill": "Phụ (阝)",
    "Road": "Sước (辶)",
    "Scooter": "Sước (辶)",
    "Spirit": "Thị (礻)",
    "Clothes": "Y (衤)",
    "Head": "Hiệt (頁)",
    "Door": "Hộ (戸)",
    "Meat": "Nhục (肉)",
    "Blood": "Huyết (血)",
    "Bone": "Cốt (骨)",
    "Skin": "Bì (皮)",
    "Life": "Sinh (生)",
    "Use": "Dụng (用)",
    "Show": "Thị (示)",
    "Stop": "Chỉ (止)",
    "Go": "Hành (行)",
    "Walk": "Sước (辶)",
    "See": "Kiến (見)",
    "Speak": "Ngôn (言)",
    "Run": "Tẩu (走)",
    "Body": "Thân (身)",
    "Long": "Trường (長)",
    "High": "Cao (高)",
    "Black": "Hắc (黒)",
    "Red": "Xích (赤)",
    "Blue": "Thanh (青)",
    "Yellow": "Hoàng (黄)",
    "Winter": "Trĩ (夂)",
    "Strike": "Phộc (攵)",
    "Weapon": "Qua (戈)",
    "Evening": "Tịch (夕)",
    "Mother": "Mẫu (母)",
    "Father": "Phụ (父)",
    "Cow": "Ngưu (牛)",
    "Sheep": "Dương (羊)",
    "Pig": "Thỉ (豕)",
    "Insect": "Trùng (虫)",
    "Grain": "Hòa (禾)",
    "Arrow": "Thỉ (矢)",
    "Axe": "Cân (斤)",
    "Bow": "Cung (弓)",
    "Box": "Phương (匚)",
    "Flag": "Phương (方)",
    "Key": "Kim (金)",
    "King": "Ngọc (玉)",
    "Nail": "Đinh (丁)",
    "Neck": "Thủ (首)",
    "Old": "Lão (老)",
    "Origin": "Nguyên (元)",
    "Plate": "Mãnh (皿)",
    "Self": "Tự (自)",
    "Shade": "Ấm (陰)",
    "Shrimp": "Trùng (虫)",
    "Slice": "Phiến (片)",
    "Spring": "Tuyền (泉)",
    "Stool": "Kỷ (几)",
    "Sweet": "Cam (甘)",
    "Tail": "Vĩ (尾)",
    "Task": "Chi (支)",
    "Temple": "Tự (寺)",
    "Tent": "Mịch (冖)",
    "Thousand": "Thiên (千)",
    "Tongue": "Thiệt (舌)",
    "Tooth": "Xỉ (歯)",
    "Treasure": "Bối (貝)",
    "Umbrella": "Tán (傘)",
    "Village": "Lý (里)",
    "Wing": "Vũ (羽)",
    "Womb": "Hối (巳)",
    "Wool": "Mao (毛)",
    "World": "Thế (世)",
    "Year": "Niên (年)",
}

_VN_DIACRITIC_RE = re.compile(
    r"[àáảãạăằắẳẵặâầấẩẫậèéẻẽẹêềếểễệìíỉĩịòóỏõọôồốổỗộơờớởỡợùúủũụưừứửữựỳýỷỹỵđ]",
    re.I,
)

_ASCII_VI_WHITELIST = {
    "vitamin", "camera", "radio", "taxi", "hotel", "piano", "guitar", "video",
    "internet", "tennis", "golf", "studio", "robot", "laser", "radar", "album",
    "bar", "bus", "club", "film", "gas", "gram", "jazz", "jean", "metro",
    "motor", "neon", "opera", "park", "pizza", "pop", "poster", "quiz", "rock",
    "salad", "sauna", "set", "show", "ski", "soda", "sport", "star", "stress",
    "sushi", "team", "tempo", "test", "tone", "top", "tour", "trio", "van",
    "visa", "volt", "watt", "web", "yoga", "zero", "email", "sofa", "menu",
    "game", "logo", "icon", "file", "data", "code", "app", "pin", "sim", "wifi",
    "bluetooth", "micro", "macro", "auto", "turbo", "super", "mini", "maxi",
    "mega", "giga", "kilo", "lit", "met", "ton", "cent", "euro", "dollar",
    "yen", "won", "pub", "cafe", "kem", "phim", "tem", "ao", "xe", "nha",
    "hoa", "tay", "tai", "rau", "chim", "mua", "ban", "com", "ca", "ga", "cho",
    "meo", "ai", "em trai", "anh trai", "cho xem", "gam", "trang", "vang",
    "ramen", "karaoke", "manga", "anime", "kimono", "sakura", "samurai", "ninja",
    "judo", "karate", "sumo", "tsunami", "origami", "tempura", "tofu", "miso",
    "wasabi", "matcha", "bonsai", "futon", "tatami", "sake", "bento",
    "album", "antenna", "barista", "blog", "brand", "byte", "cam", "card",
    "chat", "chip", "click", "clone", "combo", "comic", "comment", "copy",
    "cup", "demo", "design", "digital", "disco", "drama", "fan", "fashion",
    "fax", "festival", "filter", "flash", "format", "forum", "gel", "hero",
    "hit", "id", "idol", "image", "input", "item", "jam", "kit", "label",
    "laptop", "level", "link", "list", "live", "logic", "login", "loop",
    "mail", "map", "margin", "mask", "media", "member", "memo", "meter", "mic",
    "mix", "mode", "model", "module", "mouse", "net", "note", "ok", "online",
    "open", "option", "output", "page", "panel", "pass", "pasta", "patch",
    "pattern", "pdf", "pen", "pixel", "plan", "plastic", "plus", "point",
    "pool", "port", "post", "power", "print", "pro", "profile", "program",
    "project", "promo", "proxy", "rank", "rap", "remix", "rent", "reset",
    "review", "room", "route", "rule", "salon", "sample", "scan", "scene",
    "score", "script", "scroll", "server", "session", "share", "sheet", "shop",
    "signal", "site", "size", "slide", "slot", "snack", "solo", "sound",
    "spam", "speaker", "speed", "sponsor", "staff", "stage", "status", "steak",
    "step", "sticker", "stock", "stop", "store", "story", "style", "support",
    "surf", "switch", "sync", "system", "tab", "tag", "talk", "tank", "tape",
    "target", "taxi", "text", "theme", "ticket", "timer", "tip", "title",
    "token", "tool", "topic", "total", "track", "trend", "trick", "type",
    "unit", "update", "upload", "user", "version", "view", "vip", "virus",
    "vlog", "volume", "vote", "win", "zone", "zoom",
}

_EN_MARKER_RE = re.compile(
    r"(\bof\b|\bthe\b|\ban?\b|\bwith\b|\bfrom\b|\binto\b|\bbeing\b|\bone's\b|\bsomeone\b|\bsomething\b|\boneself\b|\betc\.|\be\.g\.|\bi\.e\.|\bby means of\b)",
    re.I,
)


def is_likely_english_gloss(text: str, meaning_en: str = "") -> bool:
    t = (text or "").strip()
    if not t:
        return False
    if _VN_DIACRITIC_RE.search(t):
        return False
    tl = t.lower()
    if tl in _ASCII_VI_WHITELIST:
        return False
    if not t.isascii():
        return False
    # Check semicolon-split Vietnamese parts (some entries combine loanwords)
    parts = [p.strip().lower() for p in re.split(r"[;,]", tl) if p.strip()]
    if parts and all(p in _ASCII_VI_WHITELIST for p in parts):
        return False
    if re.match(r"^to\s+[a-z]", tl):
        return True
    if _EN_MARKER_RE.search(tl):
        return True
    if meaning_en:
        en_l = meaning_en.lower()
        en_senses = {s.strip() for s in re.split(r"[;,]", en_l) if s.strip()}
        for p in parts:
            if p in _ASCII_VI_WHITELIST:
                continue
            if p in en_senses:
                return True
            if len(p) >= 4 and p in en_l:
                return True
    return False


def kata_to_hira(s: str) -> str:
    return "".join(chr(ord(c) - 0x60) if 0x30A1 <= ord(c) <= 0x30F6 else c for c in s)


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
        elif ch in " ・/()[]〔〕〜":
            out.append(" " if ch in " ・" else "")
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
    return re.sub(r"\s+", " ", "".join(out)).strip()


def is_kanji(ch: str) -> bool:
    u = ord(ch)
    return (0x4E00 <= u <= 0x9FFF) or (0x3400 <= u <= 0x4DBF)


def _sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        while True:
            chunk = fh.read(65536)
            if not chunk:
                break
            h.update(chunk)
    return h.hexdigest().lower()


def _gzip_decompress_capped(data: bytes, max_bytes: int = MAX_GZIP_EXTRACT_BYTES) -> bytes:
    with gzip.GzipFile(fileobj=io.BytesIO(data), mode="rb") as gf:
        out = gf.read(max_bytes + 1)
    if len(out) > max_bytes:
        raise ValueError(f"Gzip payload exceeded {max_bytes} byte decompression cap")
    return out


def fetch_bytes(url: str, cache_name: str, refresh: bool = False, max_bytes: int = MAX_FETCH_BYTES) -> bytes:
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    cached = CACHE_DIR / cache_name
    if cached.exists() and not refresh:
        if cached.stat().st_size > max_bytes:
            raise ValueError(f"Cached file {cached} exceeds {max_bytes} bytes")
        return cached.read_bytes()
    print(f"  Downloading {url} ...")
    req = urllib.request.Request(url, headers={"User-Agent": "KotoJP-DictBuilder/4.2"})
    chunks: list[bytes] = []
    total = 0
    with urllib.request.urlopen(req, timeout=90) as resp:
        while True:
            chunk = resp.read(65536)
            if not chunk:
                break
            total += len(chunk)
            if total > max_bytes:
                raise ValueError(f"Download from {url} exceeded {max_bytes} bytes")
            chunks.append(chunk)
    data = b"".join(chunks)
    cached.write_bytes(data)
    return data


def resolve_jmdict_common_url(refresh: bool = False) -> str:
    if (CACHE_DIR / "jmdict_common.tgz").exists() and not refresh:
        return ""
    raw = fetch_bytes(JMDICT_LATEST_API, "jmdict_release.json", refresh=refresh)
    rel = json.loads(raw.decode("utf-8"))
    for asset in rel.get("assets", []):
        name = asset.get("name", "")
        if name.startswith("jmdict-eng-common-") and name.endswith(".json.tgz"):
            dl_url = str(asset["browser_download_url"])
            if not dl_url.startswith("https://"):
                raise RuntimeError(f"Refusing non-HTTPS JMdict download URL: {dl_url}")
            return dl_url
    raise RuntimeError("Could not locate jmdict-eng-common-*.json.tgz in latest release")


def load_jlpt_levels(refresh: bool = False) -> dict[tuple[str, str], str]:
    levels: dict[tuple[str, str], str] = {}
    for lvl in ("N5", "N4", "N3", "N2", "N1"):
        raw = fetch_bytes(JLPT_CSV_URLS[lvl], f"jlpt_{lvl.lower()}.csv", refresh=refresh)
        reader = csv.DictReader(io.StringIO(raw.decode("utf-8-sig")))
        for row in reader:
            expr = (row.get("expression") or "").strip()
            read = (row.get("reading") or "").strip()
            if expr and (expr, read) not in levels:
                levels[(expr, read)] = lvl
            if expr and (expr, "") not in levels:
                levels[(expr, "")] = lvl
    return levels


def load_pitch_accents(refresh: bool = False) -> dict[tuple[str, str], int]:
    raw = fetch_bytes(KANJIUM_ACCENTS_URL, "kanjium_accents.txt", refresh=refresh)
    accents: dict[tuple[str, str], int] = {}
    for line in raw.decode("utf-8", errors="ignore").splitlines():
        parts = line.split("\t")
        if len(parts) < 3:
            continue
        expr, reading, acc_str = parts[0].strip(), parts[1].strip(), parts[2].strip()
        first_tok = acc_str.split(",")[0].strip()
        m = re.match(r"^(\d+)", first_tok)
        if not m:
            continue
        val = int(m.group(1))
        if (expr, reading) not in accents:
            accents[(expr, reading)] = val
        if (reading, reading) not in accents:
            accents[(reading, reading)] = val
    return accents


def load_kanjidic_vn(refresh: bool = False) -> dict[str, tuple[str, str, str]]:
    """Return map: ch -> (hanviet_upper, meaning_vi, radical_vi)."""
    data = fetch_bytes(KANJIDIC_VN_URL, "kanjidic_vn.zip", refresh=refresh)
    out: dict[str, tuple[str, str, str]] = {}
    with zipfile.ZipFile(io.BytesIO(data)) as zf:
        for name in sorted(zf.namelist()):
            if not name.startswith("kanji_bank_"):
                continue
            rows = json.loads(zf.read(name).decode("utf-8"))
            for row in rows:
                ch = row[0]
                if len(ch) != 1:
                    continue
                hv_raw = nfc(row[1] or "").strip()
                hv_first = clean_hv_token(hv_raw.split()[0]) if hv_raw else ""
                glosses_raw = row[4] or []
                clean_glosses: list[str] = []
                for g in glosses_raw:
                    s = re.sub(r"^\[[^\]]+\]\s*", "", str(g)).strip()
                    if s and s not in clean_glosses and len(s) <= 80:
                        clean_glosses.append(s)
                    if len(clean_glosses) >= 4:
                        break
                meaning_vi = "; ".join(clean_glosses)
                meta = row[5] if len(row) > 5 and isinstance(row[5], dict) else {}
                rad_raw = (meta.get("Radical") or "").strip()
                # Clean "nhị 二 (+5 nét)" -> "Nhị (二)"
                rad_clean = ""
                if rad_raw:
                    rm = re.match(r"^([^\(]+?)(?:\s*\(\+\d+\s*nét\))?$", rad_raw)
                    base = rm.group(1).strip() if rm else rad_raw
                    if base:
                        rad_clean = base[0].upper() + base[1:]
                out[ch] = (hv_first, meaning_vi, rad_clean)
    return out


def load_orme_kanji_vi(refresh: bool = False) -> dict[str, str]:
    raw = fetch_bytes(ORME_KANJI_URL, "orme_kanji.json", refresh=refresh)
    arr = json.loads(raw.decode("utf-8"))
    out: dict[str, str] = {}
    for item in arr:
        ch = (item.get("kanji") or "").strip()
        vi = ((item.get("meanings") or {}).get("vi") or "").strip()
        if len(ch) == 1 and vi:
            out[ch] = vi
    return out


def load_neko_kanji_hv(refresh: bool = False) -> dict[str, str]:
    raw = fetch_bytes(f"{NEKO_BASE_URL}/kanji.json", "neko_kanji.json", refresh=refresh)
    data = json.loads(raw.decode("utf-8"))
    out: dict[str, str] = {}
    for ch, meta in data.items():
        if len(ch) == 1:
            hv_list = meta.get("hv") or []
            if hv_list:
                tok = clean_hv_token(hv_list[0])
                if tok:
                    out[ch] = tok
    return out


def load_cleanroom_overlay(
    path: Path,
    strict: bool = False,
) -> tuple[dict[str, dict], dict[str, dict], str]:
    """Load a gzipped JSON clean-room overlay with provenance 'kotojp-cleanroom'."""
    if not path.exists():
        raise FileNotFoundError(f"Missing overlay file: {path}")
    payload = json.loads(_gzip_decompress_capped(path.read_bytes()).decode("utf-8"))
    if not isinstance(payload, dict):
        raise ValueError(f"Overlay {path} must be a JSON object")
    top_prov = str(payload.get("provenance") or "").strip()
    if top_prov != CLEANROOM_PROVENANCE:
        raise ValueError(
            f"Overlay {path} must have top-level provenance={CLEANROOM_PROVENANCE!r}, got {top_prov!r}"
        )

    def _validate_section(name: str) -> dict[str, dict]:
        sec = payload.get(name) or {}
        if not isinstance(sec, dict):
            raise ValueError(f"Overlay section {name!r} in {path} must be a JSON object")
        cleaned: dict[str, dict] = {}
        for k, v in sec.items():
            if not isinstance(v, dict):
                raise ValueError(f"Overlay {name}[{k!r}] must be an object")
            eprov = str(v.get("provenance") or top_prov).strip()
            if eprov != CLEANROOM_PROVENANCE:
                raise ValueError(
                    f"Overlay {name}[{k!r}] has unapproved provenance {eprov!r} (expected {CLEANROOM_PROVENANCE!r})"
                )
            if strict and eprov.lower() in FORBIDDEN_STRICT_PROVENANCE:
                raise ValueError(f"Overlay {name}[{k!r}] has forbidden provenance {eprov!r}")
            cleaned[nfc(str(k))] = v
        return cleaned

    return _validate_section("dict"), _validate_section("kanji"), top_prov


def _lookup_overlay_entry(
    overlay_dict: dict[str, dict] | None,
    entry_id: str,
    surface: str,
    reading: str,
) -> dict | None:
    if not overlay_dict:
        return None
    r_hira = kata_to_hira(reading)
    for key in (entry_id, f"{surface}|{reading}", f"{surface}|{r_hira}", surface):
        if key and key in overlay_dict:
            return overlay_dict[key]
    return None


def _provenance_path(pack_path: Path) -> Path:
    return Path(f"{pack_path}.provenance.json")


def _validate_strict_counts(counts: dict[str, int], label: str) -> None:
    for src, cnt in counts.items():
        if not cnt:
            continue
        low = str(src).strip().lower()
        if low in FORBIDDEN_STRICT_PROVENANCE:
            raise AssertionError(f"[STRICT] Forbidden provenance {src!r} ({cnt} entries) in {label}")
        if src not in ALLOWED_STRICT_PROVENANCE:
            raise AssertionError(f"[STRICT] Unapproved provenance {src!r} ({cnt} entries) in {label}")


def _validate_sidecar_integrity(meta: dict, pack_path: Path, actual_count: int) -> None:
    expected_sha = str(meta.get("packSha256") or "").strip().lower()
    if not expected_sha:
        raise AssertionError(f"[STRICT] Missing packSha256 in {_provenance_path(pack_path).name}")
    actual_sha = _sha256_file(pack_path)
    assert actual_sha == expected_sha, (
        f"[STRICT] packSha256 mismatch for {pack_path.name}: actual={actual_sha}, expected={expected_sha}"
    )
    expected_count = meta.get("entryCount")
    if expected_count is None:
        raise AssertionError(f"[STRICT] Missing entryCount in {_provenance_path(pack_path).name}")
    assert int(expected_count) == actual_count, (
        f"[STRICT] entryCount mismatch for {pack_path.name}: actual={actual_count}, expected={expected_count}"
    )


def _validate_strict_provenance_sources(
    dict_path: Path,
    dict_data: list[dict],
    kanji_path: Path,
    kanji_data: list[dict],
) -> None:
    found_evidence = False
    prov_file = _provenance_path(dict_path)
    if prov_file.exists():
        found_evidence = True
        meta = json.loads(prov_file.read_text(encoding="utf-8"))
        assert meta.get("strictOpenLicense") is True, (
            f"[STRICT] {prov_file.name} was not built with --strict-open-license"
        )
        _validate_sidecar_integrity(meta, dict_path, len(dict_data))
        ov_prov = meta.get("overlayProvenance")
        if ov_prov is not None:
            assert ov_prov == CLEANROOM_PROVENANCE, (
                f"[STRICT] Unapproved overlayProvenance={ov_prov!r} in {prov_file.name}"
            )
        _validate_strict_counts(meta.get("meaningVi") or {}, f"{prov_file.name}:meaningVi")
        _validate_strict_counts(meta.get("exampleJpVi") or {}, f"{prov_file.name}:exampleJpVi")
        _validate_strict_counts(meta.get("hanviet") or {}, f"{prov_file.name}:hanviet")

    k_prov_file = _provenance_path(kanji_path)
    if k_prov_file.exists():
        found_evidence = True
        k_meta = json.loads(k_prov_file.read_text(encoding="utf-8"))
        assert k_meta.get("strictOpenLicense") is True, (
            f"[STRICT] {k_prov_file.name} was not built with --strict-open-license"
        )
        _validate_sidecar_integrity(k_meta, kanji_path, len(kanji_data))
        _validate_strict_counts(k_meta.get("hanviet") or {}, f"{k_prov_file.name}:hanviet")
        if k_meta.get("meaningVi"):
            _validate_strict_counts(k_meta["meaningVi"], f"{k_prov_file.name}:meaningVi")
        if k_meta.get("strokePaths"):
            _validate_strict_counts(k_meta["strokePaths"], f"{k_prov_file.name}:strokePaths")

    inline_keys = ("provenance", "meaningViSrc", "exampleSrc", "hanvietSrc")
    for label, dataset in (("dict_core", dict_data), ("kanji_joyo", kanji_data)):
        for row in dataset:
            for key in inline_keys:
                val = str(row.get(key) or "").strip()
                if not val:
                    continue
                found_evidence = True
                if val.lower() in FORBIDDEN_STRICT_PROVENANCE:
                    raise AssertionError(
                        f"[STRICT] Forbidden provenance {val!r} on {label} entry {row.get('id') or row.get('ch')!r}"
                    )
                if val not in ALLOWED_STRICT_PROVENANCE:
                    raise AssertionError(
                        f"[STRICT] Unapproved provenance {val!r} on {label} entry {row.get('id') or row.get('ch')!r}"
                    )

    if not found_evidence:
        raise AssertionError(
            f"[STRICT] Missing provenance metadata for {dict_path} (expected {prov_file.name} or inline provenance fields)"
        )


def load_hanviet(
    vocab_items: list[dict],
    neko_hv: dict[str, str],
    kvn_map: dict[str, tuple[str, str, str]],
    overlay_kanji: dict[str, dict] | None = None,
    sources_out: dict[str, str] | None = None,
) -> dict[str, str]:
    hv: dict[str, str] = {}

    def _set(ch: str, tok: str, src: str) -> None:
        hv[ch] = tok
        if sources_out is not None:
            sources_out[ch] = src

    for ch, val in neko_hv.items():
        if ch not in hv and val:
            _set(ch, clean_hv_token(val), "neko_kanji")
    for ch, (kvn_hv, _, _) in kvn_map.items():
        if ch not in hv and kvn_hv:
            _set(ch, clean_hv_token(kvn_hv), "kanjidic_vn")
    for item in vocab_items:
        kanji = nfc(item.get("kanji", "").strip())
        hv_str = nfc(item.get("hanviet", "").strip()).upper()
        if len(kanji) == 1 and is_kanji(kanji) and hv_str and kanji not in hv:
            _set(kanji, clean_hv_token(hv_str), "vocab_data")
        elif len(kanji) >= 2 and all(is_kanji(c) for c in kanji):
            tokens = [t.strip() for t in re.split(r"[\s,\-/•]+", hv_str) if t.strip()]
            if len(tokens) == len(kanji):
                for c, tok in zip(kanji, tokens):
                    if c not in hv and len(tok) <= 10:
                        _set(c, clean_hv_token(tok), "vocab_data")
    if overlay_kanji:
        for ch, meta in overlay_kanji.items():
            if len(ch) == 1 and ch not in hv:
                tok = clean_hv_token(meta.get("hanviet", ""))
                if tok:
                    _set(ch, tok, str(meta.get("provenance") or CLEANROOM_PROVENANCE))
    # Curated overrides ALWAYS take highest priority!
    for ch, tok in HANVIET_OVERRIDES.items():
        _set(ch, nfc(tok).upper(), "hanviet_overrides")
    return hv


def derive_hanviet(word: str, hv_map: dict[str, str]) -> str:
    parts = []
    for ch in word:
        if is_kanji(ch):
            reading = hv_map.get(ch, "")
            if reading:
                tok = clean_hv_token(reading)
                if tok:
                    parts.append(tok)
    return nfc(" ".join(parts)).upper()


def load_neko_vi_dict(refresh: bool = False) -> dict[tuple[str, str], tuple[str, str, str]]:
    """Return map: (kanji, kana) -> (meaning_vi, example_jp, example_vi), plus (kanji, '') fallback."""
    out: dict[tuple[str, str], tuple[str, str, str]] = {}
    for lvl in ("n5", "n4", "n3", "n2", "n1"):
        raw = fetch_bytes(f"{NEKO_BASE_URL}/{lvl}.json", f"neko_{lvl}.json", refresh=refresh)
        arr = json.loads(raw.decode("utf-8"))
        for item in arr:
            kanji = (item.get("kanji") or item.get("kana") or "").strip()
            kana = (item.get("kana") or kanji).strip()
            vi = (item.get("v") or "").strip()
            ex = item.get("example") or {}
            ex_jp = (ex.get("text") or "").strip()
            ex_vi = ((ex.get("translation") or {}).get("text") or "").strip()
            if not vi:
                continue
            if any(s in ex_vi or s in ex_jp for s in PLACEHOLDER_EXAMPLE_SUBSTRINGS):
                ex_jp, ex_vi = "", ""
            val = (vi, ex_jp, ex_vi)
            for k in ((kanji, kana), (kanji, kata_to_hira(kana)), (kanji, "")):
                if k[0] and k not in out:
                    out[k] = val
    return out


def translate_radicals_vi(wk_radicals: list, kvn_rad: str) -> str:
    if kvn_rad:
        return kvn_rad
    if isinstance(wk_radicals, list) and wk_radicals:
        translated = []
        for r in wk_radicals[:2]:
            rs = str(r).strip()
            translated.append(RADICAL_VI_MAP.get(rs, rs))
        return ", ".join(translated)
    return ""


def load_kanjivg_strokes(refresh: bool = False) -> dict[str, list[str]]:
    """Parse KanjiVG XML into ch -> ordered list of SVG path `d` strings."""
    gz_bytes = fetch_bytes(KANJIVG_URL, "kanjivg.xml.gz", refresh=refresh)
    xml_bytes = _gzip_decompress_capped(gz_bytes)
    root = ET.fromstring(xml_bytes)
    out: dict[str, list[str]] = {}
    for el in root.iter():
        tag = el.tag.rsplit("}", 1)[-1]
        if tag != "kanji":
            continue
        kid = el.attrib.get("id", "")
        if "kanji_" not in kid:
            continue
        hex_code = kid.split("kanji_", 1)[1].strip()
        try:
            ch = chr(int(hex_code, 16))
        except ValueError:
            continue
        paths: list[str] = []
        for child in el.iter():
            if child.tag.rsplit("}", 1)[-1] == "path":
                d = re.sub(r"\s+", " ", (child.attrib.get("d") or "").strip())
                if d:
                    paths.append(d)
        if paths and ch not in out:
            out[ch] = paths
    return out


def build_kanji_pack(
    hv_map: dict[str, str],
    orme_vi: dict[str, str],
    kvn_map: dict[str, tuple[str, str, str]],
    kvg_map: dict[str, list[str]],
    refresh: bool = False,
    overlay_kanji: dict[str, dict] | None = None,
    hv_sources: dict[str, str] | None = None,
) -> tuple[list[dict], dict[str, dict[str, int]]]:
    raw = fetch_bytes(KANJI_JOUYOU_URL, "kanji_jouyou.json", refresh=refresh)
    kj: dict[str, dict] = json.loads(raw.decode("utf-8"))
    entries = []
    prov_hv: dict[str, int] = {}
    prov_vi: dict[str, int] = {}
    prov_strokes: dict[str, int] = {}
    for ch, meta in kj.items():
        if len(ch) != 1:
            continue
        jlpt_n = meta.get("jlpt_new")
        jlpt_str = f"N{jlpt_n}" if isinstance(jlpt_n, int) and 1 <= jlpt_n <= 5 else "N1"
        kvn_hv, kvn_vi, kvn_rad = kvn_map.get(ch, ("", "", ""))
        radical_str = translate_radicals_vi(meta.get("wk_radicals") or [], kvn_rad)
        meanings = meta.get("meanings") or []
        meaning_en = ", ".join(str(m) for m in meanings[:4])
        on_r = ", ".join(meta.get("readings_on") or [])
        kun_r = ", ".join(meta.get("readings_kun") or [])
        hv = nfc(hv_map.get(ch, "") or kvn_hv).upper()
        hv_src = (hv_sources or {}).get(ch, "kanjidic_vn" if (not hv_map.get(ch) and kvn_hv) else "none")
        ov_k = overlay_kanji.get(ch) if overlay_kanji else None
        if not hv and ov_k and ov_k.get("hanviet"):
            hv = clean_hv_token(ov_k["hanviet"])
            hv_src = str(ov_k.get("provenance") or CLEANROOM_PROVENANCE)
        if not hv:
            hv_src = "none"

        # Vietnamese meaning priority: orme-jp curated short VI > KanjiDictVN glosses
        meaning_vi = orme_vi.get(ch, "")
        vi_src = "orme-jp" if meaning_vi else "none"
        if not meaning_vi:
            meaning_vi = kvn_vi
            vi_src = "kanjidic_vn" if meaning_vi else "none"
        elif kvn_vi and meaning_vi.lower() not in kvn_vi.lower() and len(meaning_vi) < 40:
            # Append concise extra meaning from KanjiDictVN if distinct
            first_extra = kvn_vi.split(";")[0].strip()
            if first_extra and first_extra.lower() != meaning_vi.lower():
                meaning_vi = f"{meaning_vi}; {first_extra}"
        if not meaning_vi and ov_k and ov_k.get("meaningVi"):
            meaning_vi = nfc(str(ov_k["meaningVi"])).strip()
            vi_src = str(ov_k.get("provenance") or CLEANROOM_PROVENANCE) if meaning_vi else "none"

        strokes = kvg_map.get(ch, [])
        stroke_src = "kanjivg" if strokes else "none"
        prov_hv[hv_src] = prov_hv.get(hv_src, 0) + 1
        prov_vi[vi_src] = prov_vi.get(vi_src, 0) + 1
        prov_strokes[stroke_src] = prov_strokes.get(stroke_src, 0) + 1

        entries.append({
            "ch": ch,
            "hanviet": hv,
            "onReadings": on_r,
            "kunReadings": kun_r,
            "meaningVi": meaning_vi,
            "meaningEn": meaning_en,
            "radical": radical_str,
            "strokeCount": int(meta.get("strokes") or 0),
            "jlpt": jlpt_str,
            "grade": int(meta.get("grade") or 0),
            "strokePaths": "\n".join(strokes),
        })
    entries.sort(key=lambda x: (
        {"N5": 1, "N4": 2, "N3": 3, "N2": 4, "N1": 5}.get(x["jlpt"], 9),
        x["grade"] if x["grade"] > 0 else 99,
        x["strokeCount"],
        x["ch"],
    ))
    return entries, {"hanviet": prov_hv, "meaningVi": prov_vi, "strokePaths": prov_strokes}


def pick_pos_label(pos_list: list[str]) -> str:
    for p in pos_list:
        if p in POS_VI_LABELS:
            return POS_VI_LABELS[p]
    return ""


def lookup_vi(
    surface: str,
    reading: str,
    neko_map: dict[tuple[str, str], tuple[str, str, str]],
) -> tuple[str, str, str, str]:
    r_hira = kata_to_hira(reading)
    for k in ((surface, reading), (surface, r_hira), (surface, "")):
        if k in neko_map:
            mvi, ex_jp, ex_vi = neko_map[k]
            return (mvi, ex_jp, ex_vi, "meiiie/Tatoeba")
    return ("", "", "", "jmdict-en-only")


_GODAN_INFLECT = {
    "う": ("い", "っ", "わ", "え", "お"),
    "く": ("き", "い", "か", "け", "こ"),
    "ぐ": ("ぎ", "い", "が", "げ", "ご"),
    "す": ("し", "さ", "せ", "そ"),
    "つ": ("ち", "っ", "た", "て", "と"),
    "ぬ": ("に", "ん", "な", "ね", "の"),
    "ぶ": ("び", "ん", "ば", "べ", "ぼ"),
    "む": ("み", "ん", "ま", "め", "も"),
    "る": ("り", "っ", "ら", "れ", "ろ"),
}


def _has_clean_boundary(jp: str, start: int, end: int) -> bool:
    if end - start == 1 and is_kanji(jp[start]):
        if start > 0 and is_kanji(jp[start - 1]):
            return False
        if end < len(jp) and is_kanji(jp[end]):
            return False
        return True
    if end - start == 2 and all(0x3040 <= ord(c) <= 0x309F for c in jp[start:end]):
        if start > 0 and 0x3040 <= ord(jp[start - 1]) <= 0x309F:
            return False
        if end < len(jp) and 0x3040 <= ord(jp[end]) <= 0x309F:
            return False
        return True
    return True


def _build_example_index(pairs: list[tuple[str, str, str]]) -> dict[str, list[int]]:
    by_tok: dict[str, list[int]] = {}
    for idx, (jp, _, _) in enumerate(pairs):
        for i in range(len(jp) - 1):
            by_tok.setdefault(jp[i : i + 2], []).append(idx)
        for ch in set(jp):
            if is_kanji(ch):
                by_tok.setdefault(ch, []).append(idx)
    return by_tok


def _match_corpus_example(
    surface: str,
    reading: str,
    alt_kanjis: list[str],
    pos_tags: str,
    pairs: list[tuple[str, str, str]],
    by_tok: dict[str, list[int]],
) -> tuple[str, str, str]:
    forms: list[str] = []
    for cand in [surface] + alt_kanjis:
        if not cand:
            continue
        if len(cand) >= 2 or is_kanji(cand[0]):
            forms.append(cand)
        if cand.endswith("する") and len(cand) >= 4:
            forms.append(cand[:-2])
        if len(cand) >= 2:
            last, base = cand[-1], cand[:-1]
            if any(t in pos_tags for t in ("v1", "v5", "vk", "vs")):
                if "v1" in pos_tags and last == "る" and (len(base) >= 2 or is_kanji(base[0])):
                    forms.append(base)
                elif last in _GODAN_INFLECT and (len(base) >= 2 or is_kanji(base[0])):
                    for sfx in _GODAN_INFLECT[last]:
                        forms.append(base + sfx)
            if "adj-i" in pos_tags and last == "い" and (len(base) >= 2 or is_kanji(base[0])):
                for sfx in ("く", "か", "さ", "け"):
                    forms.append(base + sfx)
    if reading and len(reading) >= 3:
        forms.append(reading)
    elif reading and len(reading) == 2 and reading == surface and all(0x3040 <= ord(c) <= 0x309F for c in reading):
        forms.append(reading)
    for f in dict.fromkeys(forms):
        key = f[:2] if len(f) >= 2 else f
        for idx in by_tok.get(key, ()):
            jp, vi, src = pairs[idx]
            pos = jp.find(f)
            while pos != -1:
                if _has_clean_boundary(jp, pos, pos + len(f)):
                    return (jp, vi, src)
                pos = jp.find(f, pos + 1)
    return ("", "", "")


def build_dict_pack(
    vocab_items: list[dict],
    hv_map: dict[str, str],
    jlpt_map: dict[tuple[str, str], str],
    pitch_map: dict[tuple[str, str], int],
    neko_map: dict[tuple[str, str], tuple[str, str, str]],
    corpus_pairs: list[tuple[str, str, str]],
    refresh: bool = False,
    overlay_dict: dict[str, dict] | None = None,
) -> tuple[list[dict], dict[str, int], dict[str, int]]:
    jmdict_url = resolve_jmdict_common_url(refresh=refresh)
    tgz_bytes = fetch_bytes(jmdict_url, "jmdict_common.tgz", refresh=refresh)
    with tarfile.open(fileobj=io.BytesIO(tgz_bytes), mode="r:gz") as tf:
        json_member = next(m for m in tf.getmembers() if m.name.endswith(".json"))
        if json_member.size > MAX_TAR_EXTRACT_BYTES:
            raise ValueError(f"JMdict member {json_member.name} too large: {json_member.size} bytes")
        f = tf.extractfile(json_member)
        assert f is not None
        raw = f.read(MAX_TAR_EXTRACT_BYTES + 1)
        if len(raw) > MAX_TAR_EXTRACT_BYTES:
            raise ValueError(f"JMdict member {json_member.name} exceeded {MAX_TAR_EXTRACT_BYTES} bytes")
        jmdict = json.loads(raw.decode("utf-8"))

    # Sort concise natural sentences first for better corpus matching quality
    corpus_sorted = sorted(corpus_pairs, key=lambda t: (abs(len(t[0]) - 24), len(t[0])))
    corpus_idx = _build_example_index(corpus_sorted)

    prov_vi: dict[str, int] = {"vocab_data": 0, "meiiie/Tatoeba": 0, CLEANROOM_PROVENANCE: 0}
    prov_ex: dict[str, int] = {
        "vocab_data": 0,
        "meiiie/Tatoeba": 0,
        CLEANROOM_PROVENANCE: 0,
        "grammar_n5_n1": 0,
        "reading_n5_n1": 0,
    }

    entries: list[dict] = []
    seen_keys: set[tuple[str, str]] = set()
    by_pair_idx: dict[tuple[str, str], int] = {}

    # 1. Seed ALL expanded curriculum entries (7,115 words) first!
    for idx, v in enumerate(vocab_items):
        kanji = (v.get("kanji") or "").strip()
        hira = (v.get("hiragana") or kanji).strip()
        pitch = pitch_map.get((kanji, hira), pitch_map.get((kanji, kata_to_hira(hira)), -1))
        pos_tags = infer_pos_tags_from_vi(v.get("wordType", ""), kanji, hira)
        m_vi = clean_meaning_vi((v.get("meaning") or "").strip())
        fix = CURATED_DICT_FIXES.get(kanji)
        if fix and fix.get("meaningVi"):
            m_vi = fix["meaningVi"]
        ex_jp = (v.get("exampleJp") or "").strip()
        ex_vi = (v.get("exampleVi") or "").strip()
        hanviet = (v.get("hanviet") or derive_hanviet(kanji, hv_map)).strip()
        vi_src = "vocab_data"
        ex_src = "vocab_data" if (ex_jp and ex_vi) else "none"
        ov = _lookup_overlay_entry(overlay_dict, v["id"], kanji, hira)
        if ov:
            ov_prov = str(ov.get("provenance") or CLEANROOM_PROVENANCE)
            if not m_vi and ov.get("meaningVi"):
                m_vi = clean_meaning_vi(str(ov["meaningVi"]))
                if m_vi:
                    vi_src = ov_prov
            if not (ex_jp and ex_vi) and ov.get("exampleJp") and ov.get("exampleVi"):
                ex_jp = nfc(str(ov["exampleJp"])).strip()
                ex_vi = nfc(str(ov["exampleVi"])).strip()
                if ex_jp and ex_vi:
                    ex_src = ov_prov
            if not hanviet and ov.get("hanviet"):
                hanviet = nfc(str(ov["hanviet"])).strip().upper()
        entry = {
            "id": v["id"],
            "kanji": kanji,
            "hiragana": hira,
            "romaji": (v.get("romaji") or kana_to_romaji(hira)).strip(),
            "hanviet": hanviet,
            "meaningVi": m_vi,
            "meaningEn": "",
            "wordType": (v.get("wordType") or "").strip(),
            "posTags": pos_tags,
            "level": (v.get("level") or "N3").strip(),
            "pitchAccent": pitch,
            "gairaigoOrigin": "",
            "exampleJp": ex_jp,
            "exampleVi": ex_vi,
            "freqRank": idx + 1,
            "vocabId": v["id"],
        }
        key = (kanji, hira)
        by_pair_idx[key] = len(entries)
        seen_keys.add(key)
        entries.append(entry)
        prov_vi[vi_src] = prov_vi.get(vi_src, 0) + 1
        prov_ex[ex_src] = prov_ex.get(ex_src, 0) + 1

    # 2. Score and select top JMdict common entries — strongly preferring Vietnamese-translated entries!
    candidates: list[tuple[int, str, str, dict]] = []
    for w in jmdict.get("words", []):
        kanjis = w.get("kanji") or []
        kanas = w.get("kana") or []
        senses = w.get("sense") or []
        if not kanas or not senses:
            continue

        common_k = [k for k in kanjis if k.get("common")]
        chosen_k = common_k[0] if common_k else (kanjis[0] if kanjis else None)
        common_r = [r for r in kanas if r.get("common")]
        chosen_r = common_r[0] if common_r else kanas[0]

        reading = chosen_r.get("text", "").strip()
        surface = chosen_k.get("text", "").strip() if chosen_k else reading
        alt_kanjis = [k.get("text", "").strip() for k in kanjis if k.get("text") and k.get("text").strip() != surface]
        if not reading:
            continue

        glosses: list[str] = []
        pos_all: list[str] = []
        gairaigo = ""
        for s in senses[:2]:
            for g in s.get("gloss", []):
                txt = g.get("text", "").strip()
                if txt and txt not in glosses:
                    glosses.append(txt)
                    if len(glosses) >= 4:
                        break
            for p in s.get("partOfSpeech", []):
                if p not in pos_all:
                    pos_all.append(p)
            if not gairaigo:
                for ls in s.get("languageSource", []):
                    lword = (ls.get("text") or "").strip()
                    lcode = (ls.get("lang") or "eng").strip()
                    wasei = bool(ls.get("wasei"))
                    lname = LANG_NAMES_VI.get(lcode, lcode.upper())
                    if lword:
                        suffix = " (Wasei)" if wasei else ""
                        gairaigo = f"{lname}{suffix}: {lword}"
                        break
                    elif glosses and lcode in LANG_NAMES_VI:
                        suffix = " (Wasei)" if wasei else ""
                        gairaigo = f"{lname}{suffix}: {glosses[0]}"
                        break
            if len(glosses) >= 4:
                break

        meaning_en = "; ".join(glosses)
        if not meaning_en:
            continue

        # Enrich existing curriculum entry with English gloss, pitch, posTags & gairaigo!
        key = (surface, reading)
        if key in by_pair_idx:
            cur = entries[by_pair_idx[key]]
            if not cur["meaningEn"]:
                cur["meaningEn"] = meaning_en
            if pos_all and (not cur["posTags"] or len(cur["posTags"]) < 3):
                cur["posTags"] = ",".join(pos_all[:5])
            if not cur["gairaigoOrigin"] and gairaigo:
                cur["gairaigoOrigin"] = gairaigo
            if cur["pitchAccent"] < 0:
                p = pitch_map.get((surface, reading), pitch_map.get((surface, kata_to_hira(reading)), -1))
                if p >= 0:
                    cur["pitchAccent"] = p
            continue

        meaning_vi, ex_jp, ex_vi, vi_src = lookup_vi(surface, reading, neko_map)
        ex_src = "meiiie/Tatoeba" if (ex_jp and ex_vi) else "none"
        meaning_vi = clean_meaning_vi(meaning_vi, meaning_en)
        if not meaning_vi:
            vi_src = "jmdict-en-only"
        word_type = pick_pos_label(pos_all)
        if KATA_ONLY_RE.match(surface) and word_type == "Động từ":
            word_type = "Danh từ / する" if "vs" in pos_all else "Danh từ"
        fix = CURATED_DICT_FIXES.get(surface)
        if fix:
            meaning_vi = fix.get("meaningVi", meaning_vi)
            word_type = fix.get("wordType", word_type)
            if vi_src == "jmdict-en-only" and meaning_vi:
                vi_src = "vocab_data"

        # Prefer curated clean-room overlay over fuzzy corpus matching fallback
        pos_joined = ",".join(pos_all[:5])
        entry_id = f"jm_{w['id']}"
        hanviet = derive_hanviet(surface, hv_map)
        ov = _lookup_overlay_entry(overlay_dict, entry_id, surface, reading)
        if ov:
            ov_prov = str(ov.get("provenance") or CLEANROOM_PROVENANCE)
            if not meaning_vi and ov.get("meaningVi"):
                cand_vi = clean_meaning_vi(str(ov["meaningVi"]), meaning_en)
                if cand_vi:
                    meaning_vi = cand_vi
                    vi_src = ov_prov
            if not (ex_jp and ex_vi) and ov.get("exampleJp") and ov.get("exampleVi"):
                ex_jp = nfc(str(ov["exampleJp"])).strip()
                ex_vi = nfc(str(ov["exampleVi"])).strip()
                if ex_jp and ex_vi:
                    ex_src = ov_prov
            if not hanviet and ov.get("hanviet"):
                hanviet = nfc(str(ov["hanviet"])).strip().upper()

        # Fill remaining missing JP+VI example with strict boundary-clean open-license corpus match
        if not (ex_jp and ex_vi):
            m_jp, m_vi, m_src = _match_corpus_example(
                surface, reading, alt_kanjis, pos_joined, corpus_sorted, corpus_idx
            )
            if m_jp and m_vi:
                ex_jp, ex_vi, ex_src = m_jp, m_vi, m_src

        jlpt = jlpt_map.get((surface, reading), jlpt_map.get((surface, ""), ""))
        lvl_rank = {"N5": 0, "N4": 1, "N3": 2, "N2": 3, "N1": 4}.get(jlpt, 5)
        no_vi_penalty = 0 if meaning_vi else 1000
        is_common_bonus = 0 if (chosen_r.get("common") and (chosen_k is None or chosen_k.get("common"))) else 30
        has_verb_adj = 0 if any(p.startswith(("v1", "v5", "vs", "vk", "adj-i", "adj-na")) for p in pos_all) else 15
        has_ex_bonus = 0 if ex_jp else 10
        has_pitch = 0 if (surface, reading) in pitch_map or (surface, kata_to_hira(reading)) in pitch_map else 5
        score = no_vi_penalty + lvl_rank * 100 + is_common_bonus + has_verb_adj + has_ex_bonus + has_pitch

        candidates.append((score, vi_src, ex_src, {
            "id": entry_id,
            "kanji": surface,
            "hiragana": reading,
            "romaji": kana_to_romaji(reading),
            "hanviet": hanviet,
            "meaningVi": meaning_vi,
            "meaningEn": meaning_en,
            "wordType": word_type,
            "posTags": pos_joined,
            "level": jlpt if jlpt else "EXP",
            "pitchAccent": pitch_map.get((surface, reading), pitch_map.get((surface, kata_to_hira(reading)), -1)),
            "gairaigoOrigin": gairaigo,
            "exampleJp": ex_jp,
            "exampleVi": ex_vi,
            "freqRank": 0,
            "vocabId": None,
        }))

    candidates.sort(key=lambda x: (x[0], x[3]["id"]))
    rank = len(entries) + 1
    for _, vi_src, ex_src, item in candidates:
        if len(entries) >= MAX_DICT_ENTRIES:
            break
        key = (item["kanji"], item["hiragana"])
        if key in seen_keys:
            continue
        seen_keys.add(key)
        item["freqRank"] = rank
        rank += 1
        entries.append(item)
        prov_vi[vi_src] = prov_vi.get(vi_src, 0) + 1
        prov_ex[ex_src] = prov_ex.get(ex_src, 0) + 1

    return entries, prov_vi, prov_ex


def infer_pos_tags_from_vi(word_type: str, kanji: str, hira: str) -> str:
    wt = word_type.lower()
    if "nhóm 3" in wt or kanji.endswith("する") or hira.endswith("する"):
        if kanji == "来る" or hira == "くる":
            return "vk"
        return "vs-i"
    if "nhóm 2" in wt:
        return "v1"
    if "nhóm 1" in wt:
        last = hira[-1] if hira else ""
        map_godan = {"う": "v5u", "く": "v5k", "ぐ": "v5g", "す": "v5s", "つ": "v5t", "ぬ": "v5n", "ぶ": "v5b", "む": "v5m", "る": "v5r"}
        return map_godan.get(last, "v5r")
    if "tính từ na" in wt or "tính từ な" in wt:
        return "adj-na"
    if "tính từ i" in wt or "tính từ い" in wt:
        return "adj-i"
    if "danh từ" in wt:
        return "n"
    return ""


def write_gzip_json(path: Path, obj: object) -> int:
    path.parent.mkdir(parents=True, exist_ok=True)
    normalized = nfc_deep(obj)
    raw = json.dumps(normalized, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    compressed = gzip.compress(raw, compresslevel=9, mtime=0)
    path.write_bytes(compressed)
    return len(compressed)


def verify_packs(
    dict_path: Path | None = None,
    kanji_path: Path | None = None,
    strict: bool = True,
) -> int:
    vocab_path = DATA_DIR / "vocab_data.json.gz"
    dict_path = dict_path or (DATA_DIR / "dict_core.json.gz")
    kanji_path = kanji_path or (DATA_DIR / "kanji_joyo.json.gz")
    assert vocab_path.exists(), "Missing data/vocab_data.json.gz"
    assert dict_path.exists(), f"Missing {dict_path}"
    assert kanji_path.exists(), f"Missing {kanji_path}"
    vocab_data = json.loads(gzip.decompress(vocab_path.read_bytes()).decode("utf-8"))
    dict_data = json.loads(gzip.decompress(dict_path.read_bytes()).decode("utf-8"))
    kanji_data = json.loads(gzip.decompress(kanji_path.read_bytes()).decode("utf-8"))
    total_mb = (
        vocab_path.stat().st_size + dict_path.stat().st_size + kanji_path.stat().st_size
    ) / (1024 * 1024)
    print(f"[VERIFY] vocab_data.json.gz: {len(vocab_data)} entries ({vocab_path.stat().st_size / 1024:.1f} KB)")
    print(f"[VERIFY] {dict_path.name}: {len(dict_data)} entries ({dict_path.stat().st_size / 1024:.1f} KB)")
    print(f"[VERIFY] {kanji_path.name}: {len(kanji_data)} entries ({kanji_path.stat().st_size / 1024:.1f} KB)")
    print(f"[VERIFY] Combined compressed size: {total_mb:.2f} MB")

    with_vi = sum(1 for e in dict_data if (e.get("meaningVi") or "").strip())
    with_ex = sum(1 for e in dict_data if (e.get("exampleJp") or "").strip() and (e.get("exampleVi") or "").strip())
    with_pitch = sum(1 for e in dict_data if e.get("pitchAccent", -1) >= 0)
    with_gairaigo = sum(1 for e in dict_data if e.get("gairaigoOrigin"))
    k_vi = sum(1 for k in kanji_data if (k.get("meaningVi") or "").strip())
    k_hv = sum(1 for k in kanji_data if (k.get("hanviet") or "").strip())
    k_kvg = sum(
        1
        for k in kanji_data
        if (k.get("strokePaths") or "").strip()
        and all(ln[:1] in ("M", "m") for ln in k["strokePaths"].splitlines() if ln.strip())
    )

    vi_pct = 100.0 * with_vi / max(1, len(dict_data))
    ex_pct = 100.0 * with_ex / max(1, len(dict_data))
    k_vi_pct = 100.0 * k_vi / max(1, len(kanji_data))
    k_hv_pct = 100.0 * k_hv / max(1, len(kanji_data))

    en_leaks = [
        (e["kanji"], e.get("meaningVi", ""))
        for e in dict_data
        if e.get("meaningVi") and is_likely_english_gloss(e.get("meaningVi", ""), e.get("meaningEn", ""))
    ]
    print(
        f"[VERIFY] Dict meaningVi: {with_vi}/{len(dict_data)} ({vi_pct:.1f}%), "
        f"EN leaks: {len(en_leaks)}, examples JP+VI: {with_ex}/{len(dict_data)} ({ex_pct:.1f}%)"
    )
    if en_leaks:
        print(f"[VERIFY] Sample EN leaks: {en_leaks[:10]}")
    print(f"[VERIFY] Pitch accents: {with_pitch}, Gairaigo origins: {with_gairaigo}")
    print(
        f"[VERIFY] Kanji meaningVi: {k_vi}/{len(kanji_data)} ({k_vi_pct:.1f}%), "
        f"Han Viet: {k_hv}/{len(kanji_data)} ({k_hv_pct:.1f}%), KanjiVG strokes: {k_kvg}/{len(kanji_data)}"
    )

    assert len(vocab_data) == 7115, f"Expected 7115 vocab entries, got {len(vocab_data)}"
    assert len(dict_data) >= 20_000, f"Expected >= 20,000 dict entries, got {len(dict_data)}"
    assert vi_pct >= 99.0, f"Expected >= 99.0% Vietnamese dict coverage, got {vi_pct:.1f}%"
    assert ex_pct >= 99.0, f"Expected >= 99.0% JP+VI example coverage, got {ex_pct:.1f}%"
    assert k_vi_pct >= 100.0, f"Expected 100% Kanji Vietnamese coverage, got {k_vi_pct:.1f}%"
    assert k_hv_pct >= 100.0, f"Expected 100% Kanji Han Viet coverage, got {k_hv_pct:.1f}%"
    if strict:
        _validate_strict_provenance_sources(dict_path, dict_data, kanji_path, kanji_data)
        print("[VERIFY] Strict open-license provenance check passed (no jdict/javidic/hanviet-fallback).")
    assert len(en_leaks) <= 20, f"Too many English-in-VI leaks: {len(en_leaks)}"
    assert with_ex >= 2_000, f"Expected >= 2,000 JP+VI examples, got {with_ex}"
    assert len(kanji_data) == 2136, f"Expected 2136 Joyo Kanji, got {len(kanji_data)}"
    assert k_kvg >= 2130, f"Expected >= 2130 KanjiVG stroke entries, got {k_kvg}"
    assert total_mb <= 5.5, f"Packs exceeded 5.5 MB budget: {total_mb:.2f} MB"

    # Strict v4.4 credibility assertions
    for label, dataset in (("vocab_data", vocab_data), ("dict_core", dict_data), ("kanji_joyo", kanji_data)):
        nfd_cnt, nfd_samp = count_nfd_strings(dataset)
        assert nfd_cnt == 0, f"Found {nfd_cnt} NFD strings in {label}: {nfd_samp}"

    dict_ids = [e["id"] for e in dict_data]
    assert len(dict_ids) == len(set(dict_ids)), "Duplicate dict_core IDs detected"
    kanji_chs = [k["ch"] for k in kanji_data]
    assert len(kanji_chs) == len(set(kanji_chs)), "Duplicate kanji_joyo chars detected"

    vocab_id_set = {v["id"] for v in vocab_data}
    linked_ids = [e["vocabId"] for e in dict_data if e.get("vocabId")]
    broken_links = [vid for vid in linked_ids if vid not in vocab_id_set]
    assert not broken_links, f"Broken vocabId links in dict_core: {broken_links[:10]}"
    assert set(linked_ids) == vocab_id_set, f"Missing vocabId links in dict_core: {len(vocab_id_set - set(linked_ids))}"

    kata_verbs = [e["kanji"] for e in dict_data if KATA_ONLY_RE.match(e["kanji"]) and e.get("wordType") == "Động từ"]
    assert not kata_verbs, f"Pure Katakana nouns tagged 'Động từ' in dict_core: {kata_verbs[:10]}"

    placeholder_ex = [
        (e["id"], e["kanji"], e.get("exampleVi", ""))
        for e in dict_data
        if any(
            s in (e.get("exampleVi") or "") or s in (e.get("exampleJp") or "")
            for s in PLACEHOLDER_EXAMPLE_SUBSTRINGS
        )
    ]
    assert not placeholder_ex, f"Placeholder/misaligned example found in dict_core ({len(placeholder_ex)}): {placeholder_ex[:10]}"

    invalid_kanji_jlpt = [
        (k["ch"], k.get("jlpt", ""))
        for k in kanji_data
        if k.get("jlpt", "") not in VALID_JLPT_LEVELS
    ]
    assert not invalid_kanji_jlpt, (
        f"Invalid/empty JLPT tags in kanji_joyo ({len(invalid_kanji_jlpt)}): {invalid_kanji_jlpt[:10]}"
    )
    jlpt_dist = {lvl: sum(1 for k in kanji_data if k.get("jlpt") == lvl) for lvl in ("N5", "N4", "N3", "N2", "N1")}
    print(f"[VERIFY] Kanji JLPT distribution: {jlpt_dist} (total={sum(jlpt_dist.values())}/{len(kanji_data)})")

    mojibake = [(e["id"], e["kanji"], e.get("meaningVi", "")) for e in dict_data if MOJIBAKE_RE.search(e.get("meaningVi", ""))]
    assert not mojibake, f"Mojibake found in dict_core meaningVi: {mojibake[:10]}"

    dup_glosses = []
    csv_corrupt = []
    for e in dict_data:
        mv = e.get("meaningVi") or ""
        parts = [p.strip().lower() for p in re.split(r"[;,]", mv) if p.strip()]
        if len(parts) != len(set(parts)):
            dup_glosses.append((e["id"], e["kanji"], mv))
        if CSV_CORRUPT_RE.search(mv) or STAR_POS_RE.match(mv.strip()):
            csv_corrupt.append((e["id"], e["kanji"], mv))
    assert not dup_glosses, f"Duplicate-case glosses found ({len(dup_glosses)}): {dup_glosses[:10]}"
    assert not csv_corrupt, f"CSV/POS corruption found in meaningVi ({len(csv_corrupt)}): {csv_corrupt[:10]}"

    k_map = {k["ch"]: k for k in kanji_data}
    assert k_map["会"]["hanviet"] == "HỘI", f"Kanji 会 HV={k_map['会']['hanviet']!r}"
    assert k_map["行"]["hanviet"] == "HÀNH", f"Kanji 行 HV={k_map['行']['hanviet']!r}"
    assert k_map["財"]["hanviet"] == "TÀI", f"Kanji 財 HV={k_map['財']['hanviet']!r}"
    assert k_map["負"]["hanviet"] == "PHỤ", f"Kanji 負 HV={k_map['負']['hanviet']!r}"
    assert k_map["実"]["hanviet"] == "THỰC", f"Kanji 実 HV={k_map['実']['hanviet']!r}"
    assert k_map["率"]["hanviet"] == "SUẤT", f"Kanji 率 HV={k_map['率']['hanviet']!r}"

    d_by_kanji = {}
    for e in dict_data:
        d_by_kanji.setdefault(e["kanji"], e)
    for word, expected_hv in [("会社", "HỘI XÃ"), ("社会", "XÃ HỘI"), ("会議室", "HỘI NGHỊ THẤT"), ("会う", "HỘI")]:
        actual = d_by_kanji[word]["hanviet"]
        assert actual == expected_hv, f"Dict {word} HV={actual!r}, expected {expected_hv!r}"
    assert d_by_kanji["愚図愚図"]["meaningVi"] == "lề mề; chậm chạp; chần chừ", d_by_kanji["愚図愚図"]
    assert "tính tiền" in d_by_kanji["愛想"]["exampleVi"].lower(), d_by_kanji["愛想"]
    assert "âm 6 độ" in d_by_kanji["マイナス"]["exampleVi"].lower(), d_by_kanji["マイナス"]
    assert "quận trưởng" not in d_by_kanji["福岡"]["meaningVi"].lower(), d_by_kanji["福岡"]
    assert "đầu tư" in d_by_kanji["投入"]["meaningVi"].lower(), d_by_kanji["投入"]
    assert "giỏ rác" not in d_by_kanji["綺麗"]["meaningVi"].lower(), d_by_kanji["綺麗"]

    print(
        f"[VERIFY] 0 NFD, 0 dup IDs, 0 dup-case glosses, 0 CSV/POS leaks, 0 broken vocabId links, "
        f"0 placeholder examples, 2136/2136 valid kanji JLPT, "
        f"7115/7115 synced, 0 Katakana 'Động từ', 0 mojibake, examples={ex_pct:.1f}%, HV & fixes OK!"
    )
    print("[OK] Offline Vietnamese dictionary & Joyo KanjiVG packs verified!")
    return 0


def _load_extra_corpus_pairs(
    vocab_items: list[dict],
    neko_map: dict[tuple[str, str], tuple[str, str, str]],
) -> list[tuple[str, str, str]]:
    pairs: list[tuple[str, str, str]] = []
    seen_jp: set[str] = set()
    for _, ex_jp, ex_vi in neko_map.values():
        if ex_jp and ex_vi and ex_jp not in seen_jp:
            seen_jp.add(ex_jp)
            pairs.append((ex_jp, ex_vi, "meiiie/Tatoeba"))
    for v in vocab_items:
        ex_jp = (v.get("exampleJp") or "").strip()
        ex_vi = (v.get("exampleVi") or "").strip()
        if ex_jp and ex_vi and ex_jp not in seen_jp:
            seen_jp.add(ex_jp)
            pairs.append((ex_jp, ex_vi, "vocab_data"))
    grammar_gz = DATA_DIR / "grammar_n5_n1.json.gz"
    if grammar_gz.exists():
        for g in json.loads(_gzip_decompress_capped(grammar_gz.read_bytes()).decode("utf-8")):
            for jpk, vik in (("exampleJp", "exampleVi"), ("example2Jp", "example2Vi")):
                ex_jp = (g.get(jpk) or "").strip()
                ex_vi = (g.get(vik) or "").strip()
                if ex_jp and ex_vi and ex_jp not in seen_jp:
                    seen_jp.add(ex_jp)
                    pairs.append((ex_jp, ex_vi, "grammar_n5_n1"))
    reading_gz = DATA_DIR / "reading_n5_n1.json.gz"
    if reading_gz.exists():
        for p in json.loads(_gzip_decompress_capped(reading_gz.read_bytes()).decode("utf-8")):
            jps = [s.strip() for s in re.split(r"(?<=[。！？])", p["passageJp"].replace("\n", "")) if s.strip()]
            vis = [s.strip() for s in re.split(r"(?<=[.!?])", p["translationVi"].replace("\n", " ")) if s.strip()]
            if len(jps) == len(vis):
                for jp, vi in zip(jps, vis):
                    if jp not in seen_jp and 5 <= len(jp) <= 100:
                        seen_jp.add(jp)
                        pairs.append((jp, vi, "reading_n5_n1"))
    return pairs


def _print_provenance(label: str, counts: dict[str, int], total: int) -> None:
    print(f"[PROVENANCE] {label}:")
    for src, cnt in sorted(counts.items(), key=lambda kv: -kv[1]):
        print(f"    {src:<18} {cnt:>6} ({100.0 * cnt / max(1, total):5.1f}%)")


def main() -> int:
    parser = argparse.ArgumentParser(description="Build KotoJP offline Vietnamese dictionary & Kanji packs")
    parser.add_argument("--verify", action="store_true", help="Only verify existing packs")
    parser.add_argument("--refresh", action="store_true", help="Re-download source caches")
    parser.add_argument(
        "--strict-open-license",
        action="store_true",
        help="Compatibility flag (strict open-license mode is now the default)",
    )
    parser.add_argument(
        "--overlay",
        type=Path,
        default=DATA_DIR / "cleanroom_vi_overrides.json.gz",
        help="Gzipped JSON clean-room overlay file with provenance 'kotojp-cleanroom' (default: data/cleanroom_vi_overrides.json.gz)",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=None,
        help="Optional override output path for dict_core.json.gz",
    )
    parser.add_argument(
        "--kanji-output",
        type=Path,
        default=None,
        help="Optional override output path for kanji_joyo.json.gz",
    )
    args = parser.parse_args()

    dict_out = args.output or (DATA_DIR / "dict_core.json.gz")
    kanji_out = args.kanji_output or (DATA_DIR / "kanji_joyo.json.gz")
    if args.verify:
        return verify_packs(dict_path=dict_out, kanji_path=kanji_out, strict=True)

    overlay_dict, overlay_kanji, overlay_prov = load_cleanroom_overlay(args.overlay, strict=True)
    print(
        f"Loaded clean-room overlay {args.overlay} (provenance={overlay_prov}): "
        f"{len(overlay_dict)} dict entries, {len(overlay_kanji)} kanji entries."
    )

    DATA_DIR.mkdir(parents=True, exist_ok=True)
    vocab_gz = DATA_DIR / "vocab_data.json.gz"
    if not vocab_gz.exists():
        raise FileNotFoundError(f"Missing canonical vocabulary pack: {vocab_gz}")
    vocab_items = json.loads(gzip.decompress(vocab_gz.read_bytes()).decode("utf-8-sig"))
    print(f"Loaded {len(vocab_items)} expanded curriculum vocabulary entries. Mode: STRICT OPEN-LICENSE + kotojp-cleanroom")

    print("1/6 Loading KanjiDictVN, orme-jp VI & Hán Việt readings...")
    kvn_map = load_kanjidic_vn(refresh=args.refresh)
    orme_vi = load_orme_kanji_vi(refresh=args.refresh)
    neko_hv = load_neko_kanji_hv(refresh=args.refresh)
    hv_sources: dict[str, str] = {}
    hv_map = load_hanviet(
        vocab_items,
        neko_hv,
        kvn_map,
        overlay_kanji=overlay_kanji,
        sources_out=hv_sources,
    )
    prov_hv: dict[str, int] = {}
    for src in hv_sources.values():
        prov_hv[src] = prov_hv.get(src, 0) + 1
    print(f"    KanjiDictVN: {len(kvn_map)}, orme-jp VI: {len(orme_vi)}, Hán Việt: {len(hv_map)}")

    print("2/6 Loading JLPT N5-N1 level tags...")
    jlpt_map = load_jlpt_levels(refresh=args.refresh)

    print("3/6 Loading Kanjium pitch accents...")
    pitch_map = load_pitch_accents(refresh=args.refresh)
    print(f"    Loaded {len(pitch_map)} pitch accent entries.")

    print("4/6 Loading Vietnamese dictionary & example layers...")
    neko_map = load_neko_vi_dict(refresh=args.refresh)
    corpus_pairs = _load_extra_corpus_pairs(vocab_items, neko_map)
    print(f"    meiiie VI keys: {len(neko_map)}, corpus JP+VI pairs: {len(corpus_pairs)}")

    print("5/6 Loading KanjiVG stroke order & building packs...")
    kvg_map = load_kanjivg_strokes(refresh=args.refresh)
    print(f"    Loaded KanjiVG strokes for {len(kvg_map)} characters.")
    kanji_pack, kanji_prov = build_kanji_pack(
        hv_map,
        orme_vi,
        kvn_map,
        kvg_map,
        refresh=args.refresh,
        overlay_kanji=overlay_kanji,
        hv_sources=hv_sources,
    )
    dict_pack, prov_vi, prov_ex = build_dict_pack(
        vocab_items,
        hv_map,
        jlpt_map,
        pitch_map,
        neko_map,
        corpus_pairs,
        refresh=args.refresh,
        overlay_dict=overlay_dict,
    )

    print("6/6 Writing compressed packs...")
    d_bytes = write_gzip_json(dict_out, dict_pack)
    d_sha = _sha256_file(dict_out)
    print(f"Wrote {dict_out} ({d_bytes / 1024:.1f} KB, {len(dict_pack)} entries, sha256={d_sha[:12]}...)")
    write_kanji = args.kanji_output is not None or args.output is None
    if write_kanji:
        k_bytes = write_gzip_json(kanji_out, kanji_pack)
        k_sha = _sha256_file(kanji_out)
        print(f"Wrote {kanji_out} ({k_bytes / 1024:.1f} KB, {len(kanji_pack)} entries, sha256={k_sha[:12]}...)")
    prov_meta = {
        "strictOpenLicense": True,
        "packSha256": d_sha,
        "entryCount": len(dict_pack),
        "overlayProvenance": overlay_prov,
        "meaningVi": {k: v for k, v in sorted(prov_vi.items()) if v},
        "exampleJpVi": {k: v for k, v in sorted(prov_ex.items()) if v},
        "hanviet": {k: v for k, v in sorted(prov_hv.items()) if v},
    }
    prov_out = _provenance_path(dict_out)
    prov_out.write_text(json.dumps(prov_meta, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {prov_out}")
    if write_kanji:
        k_prov_out = _provenance_path(kanji_out)
        k_prov_meta = {
            "strictOpenLicense": True,
            "packSha256": k_sha,
            "entryCount": len(kanji_pack),
            "overlayProvenance": overlay_prov,
            "hanviet": {k: v for k, v in sorted(kanji_prov["hanviet"].items()) if v},
            "meaningVi": {k: v for k, v in sorted(kanji_prov["meaningVi"].items()) if v},
            "strokePaths": {k: v for k, v in sorted(kanji_prov["strokePaths"].items()) if v},
        }
        k_prov_out.write_text(json.dumps(k_prov_meta, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print(f"Wrote {k_prov_out}")
    _print_provenance("meaningVi sources", prov_meta["meaningVi"], len(dict_pack))
    _print_provenance("exampleJp/Vi sources", prov_meta["exampleJpVi"], len(dict_pack))
    _print_provenance("kanji hanviet sources (2136 Joyo)", k_prov_meta["hanviet"] if write_kanji else kanji_prov["hanviet"], len(kanji_pack))
    return verify_packs(dict_path=dict_out, kanji_path=kanji_out, strict=True)


if __name__ == "__main__":
    raise SystemExit(main())
