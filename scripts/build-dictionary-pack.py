#!/usr/bin/env python3
"""
Build KotoJP offline Vietnamese dictionary & Jōyō Kanji packs (100% reproducible, CI-clean):
  1. data/dict_core.json.gz  (23,000 high-frequency N5–N1 words with real Vietnamese meanings)
  2. data/kanji_joyo.json.gz (2,136 Jōyō Kanji with Hán Việt, Vietnamese meanings, Vietnamese radicals)

Open-license sources (documented in THIRD_PARTY_NOTICES.md):
  - KotoJP expanded data/vocab_data.json.gz (7,115 N5-N1 entries, 100% JP/VI examples)
  - meiiie/hoc-tieng-nhat (N5–N1 Vietnamese glosses + Tatoeba CC BY 2.0 FR JP/VI examples, MIT)
  - vimitan/tu-dien-nhat-viet-yomitan (Hoang8F JDict & JaViDic clean Vietnamese glosses)
  - EDRDG JMdict (simplified common) — CC-BY-SA 4.0
  - KANJIDIC2 / davidluzgouveia kanji-data — CC-BY-SA 4.0
  - orme-jp/jlpt-kanji (Vietnamese Kanji meanings) — CC-BY-SA 4.0
  - trungnt2910/KanjiDictVN (Hán Nôm Kanji glosses & Hán Việt) — MIT
  - Kanjium pitch accent data — CC-BY-SA 4.0
  - elzup/jlpt-word-list (N5–N1 tags) — MIT
  - vanvuvuong/japanese_anki_generator hanviet.json — Sino-Vietnamese readings
"""

from __future__ import annotations

import argparse
import csv
import gzip
import io
import json
import re
import tarfile
import unicodedata
import urllib.request
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA_DIR = ROOT / "data"
CACHE_DIR = ROOT / "scripts" / ".dict_cache"

JMDICT_LATEST_API = "https://api.github.com/repos/scriptin/jmdict-simplified/releases/latest"
KANJI_JOUYOU_URL = "https://raw.githubusercontent.com/davidluzgouveia/kanji-data/master/kanji-jouyou.json"
KANJIUM_ACCENTS_URL = "https://raw.githubusercontent.com/mifunetoshiro/kanjium/master/data/source_files/raw/accents.txt"
HANVIET_URL = "https://raw.githubusercontent.com/vanvuvuong/japanese_anki_generator/master/data/hanviet.json"
NEKO_BASE_URL = "https://raw.githubusercontent.com/meiiie/hoc-tieng-nhat/main/data"
ORME_KANJI_URL = "https://raw.githubusercontent.com/orme-jp/jlpt-kanji/main/jlpt-kanji.json"
KANJIDIC_VN_URL = "https://github.com/trungnt2910/KanjiDictVN/releases/download/trungnt2910.hannom.20251225-154650.kanjidic2.2025-345/KANJIDIC_vietnamese.zip"
JDICT_VI_URL = "https://raw.githubusercontent.com/vimitan/tu-dien-nhat-viet-yomitan/main/dicts/hoang8f_jdict.zip"
JAVIDIC_VI_URL = "https://raw.githubusercontent.com/vimitan/tu-dien-nhat-viet-yomitan/main/dicts/javidic.zip"
KANJIVG_URL = "https://github.com/KanjiVG/kanjivg/releases/download/r20260714/kanjivg-20260714.xml.gz"
JLPT_CSV_URLS = {
    "N5": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n5.csv",
    "N4": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n4.csv",
    "N3": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n3.csv",
    "N2": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n2.csv",
    "N1": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n1.csv",
}

MAX_DICT_ENTRIES = 23_000

KATA_ONLY_RE = re.compile(r"^[\u30A0-\u30FFー・]+$")
MOJIBAKE_RE = re.compile(r"[a-zà-ỹA-ZÀ-Ỹ]\?[a-zà-ỹA-ZÀ-Ỹ]|\?\?|\ufffd")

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
    # Corrupted entries in vanvuvuong hanviet.json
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


def fetch_bytes(url: str, cache_name: str, refresh: bool = False) -> bytes:
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    cached = CACHE_DIR / cache_name
    if cached.exists() and not refresh:
        return cached.read_bytes()
    print(f"  Downloading {url} ...")
    req = urllib.request.Request(url, headers={"User-Agent": "KotoJP-DictBuilder/4.1"})
    with urllib.request.urlopen(req, timeout=90) as resp:
        data = resp.read()
    cached.write_bytes(data)
    return data


def resolve_jmdict_common_url(refresh: bool = False) -> str:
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


def load_hanviet(
    vocab_items: list[dict],
    neko_hv: dict[str, str],
    kvn_map: dict[str, tuple[str, str, str]],
    refresh: bool = False,
) -> dict[str, str]:
    raw = fetch_bytes(HANVIET_URL, "hanviet.json", refresh=refresh)
    hv_raw: dict[str, str] = json.loads(raw.decode("utf-8"))
    hv: dict[str, str] = {}
    for ch, val in hv_raw.items():
        if len(ch) == 1:
            tok = clean_hv_token(val)
            if tok:
                hv[ch] = tok
    for ch, val in neko_hv.items():
        if ch not in hv and val:
            hv[ch] = clean_hv_token(val)
    for ch, (kvn_hv, _, _) in kvn_map.items():
        if ch not in hv and kvn_hv:
            hv[ch] = clean_hv_token(kvn_hv)
    for item in vocab_items:
        kanji = nfc(item.get("kanji", "").strip())
        hv_str = nfc(item.get("hanviet", "").strip()).upper()
        if len(kanji) == 1 and is_kanji(kanji) and hv_str and kanji not in hv:
            hv[kanji] = clean_hv_token(hv_str)
        elif len(kanji) >= 2 and all(is_kanji(c) for c in kanji):
            tokens = [t.strip() for t in re.split(r"[\s,\-/•]+", hv_str) if t.strip()]
            if len(tokens) == len(kanji):
                for c, tok in zip(kanji, tokens):
                    if c not in hv and len(tok) <= 10:
                        hv[c] = clean_hv_token(tok)
    # Curated overrides ALWAYS take highest priority!
    for ch, tok in HANVIET_OVERRIDES.items():
        hv[ch] = nfc(tok).upper()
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
            val = (vi, ex_jp, ex_vi)
            for k in ((kanji, kana), (kanji, kata_to_hira(kana)), (kanji, "")):
                if k[0] and k not in out:
                    out[k] = val
    return out


def clean_yomitan_jdict_gloss(gloss_list: list) -> str:
    """Extract crisp Vietnamese meanings from Hoang8F JDict term_bank glosses."""
    pieces: list[str] = []
    for g in gloss_list:
        if not isinstance(g, str):
            continue
        for line in g.splitlines():
            t = line.strip()
            if not t:
                continue
            # Skip POS marker lines like "* n", "* v1", "abbr", "personal computer"
            if t.startswith("* ") or t.startswith("〘") or t.startswith("「") or t.startswith("Ghi chú:"):
                continue
            if t.startswith("- "):
                t = t[2:].strip()
            if t.endswith(" ."):
                t = t[:-2].strip()
            elif t.endswith(".") and len(t) < 40 and " " not in t:
                t = t[:-1].strip()
            # Drop example sentence pairs containing Japanese kanji/kana followed by ':'
            if ":" in t and any(0x3040 <= ord(c) <= 0x9FFF for c in t.split(":")[0]):
                continue
            # Drop pure ASCII English lines with no Vietnamese diacritics when short POS
            if t in ("n", "v", "adj", "adv", "abbr", "exp", "int", "conj", "prt", "pn"):
                continue
            if len(t) > 100 or MOJIBAKE_RE.search(t):
                continue
            if t and t not in pieces:
                pieces.append(nfc(t))
    # Prefer Vietnamese-looking glosses first if mixed with English
    vn_pieces = [p for p in pieces if _VN_DIACRITIC_RE.search(p)]
    chosen = vn_pieces if vn_pieces else [
        p for p in pieces if any(c.isalpha() for c in p) and not is_likely_english_gloss(p)
    ]
    if not chosen:
        return ""
    res = "; ".join(chosen[:3])
    if len(res) > 140:
        res = res[:137].rstrip(" ;,") + "..."
    return res


def load_jdict_vi_map(refresh: bool = False) -> dict[tuple[str, str], str]:
    out: dict[tuple[str, str], str] = {}
    data = fetch_bytes(JDICT_VI_URL, "jdict.zip", refresh=refresh)
    with zipfile.ZipFile(io.BytesIO(data)) as zf:
        for name in sorted(zf.namelist()):
            if not name.startswith("term_bank_"):
                continue
            rows = json.loads(zf.read(name).decode("utf-8"))
            for row in rows:
                surface = (row[0] or "").strip()
                reading = (row[1] or surface).strip()
                if not surface:
                    continue
                vi = clean_yomitan_jdict_gloss(row[5] if len(row) > 5 and isinstance(row[5], list) else [])
                if not vi:
                    continue
                for key in ((surface, reading), (surface, kata_to_hira(reading)), (surface, "")):
                    if key not in out:
                        out[key] = vi
    return out


def clean_javidic_gloss(gloss_list: list) -> str:
    pieces: list[str] = []
    for g in gloss_list:
        if not isinstance(g, str):
            continue
        for line in g.splitlines():
            t = line.strip()
            if not t or t.startswith("「") or t.startswith("〘") or t.startswith("Ghi chú:"):
                continue
            if ":" in t and any(0x3040 <= ord(c) <= 0x9FFF for c in t.split(":")[0]):
                continue
            if re.match(r"^[a-z,\s]+$", t):
                continue
            t = re.sub(r"\s*\.$", "", t).strip()
            if t and len(t) <= 100 and not MOJIBAKE_RE.search(t) and t not in pieces:
                pieces.append(nfc(t))
    if not pieces:
        return ""
    res = "; ".join(pieces[:3])
    return res[:137].rstrip(" ;,") + "..." if len(res) > 140 else res


def load_javidic_vi_map(refresh: bool = False) -> dict[tuple[str, str], str]:
    out: dict[tuple[str, str], str] = {}
    data = fetch_bytes(JAVIDIC_VI_URL, "javidic.zip", refresh=refresh)
    with zipfile.ZipFile(io.BytesIO(data)) as zf:
        for name in sorted(zf.namelist()):
            if not name.startswith("term_bank_"):
                continue
            rows = json.loads(zf.read(name).decode("utf-8"))
            for row in rows:
                surface = (row[0] or "").strip()
                reading = (row[1] or surface).strip()
                if not surface:
                    continue
                vi = clean_javidic_gloss(row[5] if len(row) > 5 and isinstance(row[5], list) else [])
                if not vi:
                    continue
                for key in ((surface, reading), (surface, kata_to_hira(reading)), (surface, "")):
                    if key not in out:
                        out[key] = vi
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
    xml_bytes = gzip.decompress(gz_bytes)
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
) -> list[dict]:
    raw = fetch_bytes(KANJI_JOUYOU_URL, "kanji_jouyou.json", refresh=refresh)
    kj: dict[str, dict] = json.loads(raw.decode("utf-8"))
    entries = []
    for ch, meta in kj.items():
        if len(ch) != 1:
            continue
        jlpt_n = meta.get("jlpt_new")
        jlpt_str = f"N{jlpt_n}" if isinstance(jlpt_n, int) and 1 <= jlpt_n <= 5 else ""
        kvn_hv, kvn_vi, kvn_rad = kvn_map.get(ch, ("", "", ""))
        radical_str = translate_radicals_vi(meta.get("wk_radicals") or [], kvn_rad)
        meanings = meta.get("meanings") or []
        meaning_en = ", ".join(str(m) for m in meanings[:4])
        on_r = ", ".join(meta.get("readings_on") or [])
        kun_r = ", ".join(meta.get("readings_kun") or [])
        hv = nfc(hv_map.get(ch, "") or kvn_hv).upper()

        # Vietnamese meaning priority: orme-jp curated short VI > KanjiDictVN glosses
        meaning_vi = orme_vi.get(ch, "")
        if not meaning_vi:
            meaning_vi = kvn_vi
        elif kvn_vi and meaning_vi.lower() not in kvn_vi.lower() and len(meaning_vi) < 40:
            # Append concise extra meaning from KanjiDictVN if distinct
            first_extra = kvn_vi.split(";")[0].strip()
            if first_extra and first_extra.lower() != meaning_vi.lower():
                meaning_vi = f"{meaning_vi}; {first_extra}"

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
            "strokePaths": "\n".join(kvg_map.get(ch, [])),
        })
    entries.sort(key=lambda x: (
        {"N5": 1, "N4": 2, "N3": 3, "N2": 4, "N1": 5}.get(x["jlpt"], 9),
        x["grade"] if x["grade"] > 0 else 99,
        x["strokeCount"],
        x["ch"],
    ))
    return entries


def pick_pos_label(pos_list: list[str]) -> str:
    for p in pos_list:
        if p in POS_VI_LABELS:
            return POS_VI_LABELS[p]
    return ""


def lookup_vi(
    surface: str,
    reading: str,
    meaning_en: str,
    neko_map: dict[tuple[str, str], tuple[str, str, str]],
    jdict_map: dict[tuple[str, str], str],
    javidic_map: dict[tuple[str, str], str],
) -> tuple[str, str, str]:
    r_hira = kata_to_hira(reading)
    for k in ((surface, reading), (surface, r_hira), (surface, "")):
        if k in neko_map:
            return neko_map[k]
    for k in ((surface, reading), (surface, r_hira), (surface, "")):
        if k in jdict_map:
            cand = jdict_map[k]
            if not is_likely_english_gloss(cand, meaning_en):
                return (cand, "", "")
    for k in ((surface, reading), (surface, r_hira), (surface, "")):
        if k in javidic_map:
            cand = javidic_map[k]
            if not is_likely_english_gloss(cand, meaning_en):
                return (cand, "", "")
    return ("", "", "")


def build_dict_pack(
    vocab_items: list[dict],
    hv_map: dict[str, str],
    jlpt_map: dict[tuple[str, str], str],
    pitch_map: dict[tuple[str, str], int],
    neko_map: dict[tuple[str, str], tuple[str, str, str]],
    jdict_map: dict[tuple[str, str], str],
    javidic_map: dict[tuple[str, str], str],
    refresh: bool = False,
) -> list[dict]:
    jmdict_url = resolve_jmdict_common_url(refresh=refresh)
    tgz_bytes = fetch_bytes(jmdict_url, "jmdict_common.tgz", refresh=refresh)
    with tarfile.open(fileobj=io.BytesIO(tgz_bytes), mode="r:gz") as tf:
        json_member = next(m for m in tf.getmembers() if m.name.endswith(".json"))
        f = tf.extractfile(json_member)
        assert f is not None
        jmdict = json.load(f)

    entries: list[dict] = []
    seen_keys: set[tuple[str, str]] = set()
    by_pair_idx: dict[tuple[str, str], int] = {}

    # 1. Seed ALL expanded curriculum entries (N5 + N4 + N3 = 2,074 words) first!
    for idx, v in enumerate(vocab_items):
        kanji = (v.get("kanji") or "").strip()
        hira = (v.get("hiragana") or kanji).strip()
        pitch = pitch_map.get((kanji, hira), pitch_map.get((kanji, kata_to_hira(hira)), -1))
        pos_tags = infer_pos_tags_from_vi(v.get("wordType", ""), kanji, hira)
        entry = {
            "id": v["id"],
            "kanji": kanji,
            "hiragana": hira,
            "romaji": (v.get("romaji") or kana_to_romaji(hira)).strip(),
            "hanviet": (v.get("hanviet") or derive_hanviet(kanji, hv_map)).strip(),
            "meaningVi": (v.get("meaning") or "").strip(),
            "meaningEn": "",
            "wordType": (v.get("wordType") or "").strip(),
            "posTags": pos_tags,
            "level": (v.get("level") or "N3").strip(),
            "pitchAccent": pitch,
            "gairaigoOrigin": "",
            "exampleJp": (v.get("exampleJp") or "").strip(),
            "exampleVi": (v.get("exampleVi") or "").strip(),
            "freqRank": idx + 1,
            "vocabId": v["id"],
        }
        key = (kanji, hira)
        by_pair_idx[key] = len(entries)
        seen_keys.add(key)
        entries.append(entry)

    # 2. Score and select top JMdict common entries — strongly preferring Vietnamese-translated entries!
    candidates: list[tuple[int, dict]] = []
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

        meaning_vi, ex_jp, ex_vi = lookup_vi(
            surface, reading, meaning_en, neko_map, jdict_map, javidic_map
        )
        if is_likely_english_gloss(meaning_vi, meaning_en) or (meaning_vi and MOJIBAKE_RE.search(meaning_vi)):
            meaning_vi = ""
        word_type = pick_pos_label(pos_all)
        if KATA_ONLY_RE.match(surface) and word_type == "Động từ":
            word_type = "Danh từ / する" if "vs" in pos_all else "Danh từ"
        fix = CURATED_DICT_FIXES.get(surface)
        if fix:
            meaning_vi = fix.get("meaningVi", meaning_vi)
            word_type = fix.get("wordType", word_type)
        jlpt = jlpt_map.get((surface, reading), jlpt_map.get((surface, ""), ""))
        lvl_rank = {"N5": 0, "N4": 1, "N3": 2, "N2": 3, "N1": 4}.get(jlpt, 5)
        no_vi_penalty = 0 if meaning_vi else 1000
        is_common_bonus = 0 if (chosen_r.get("common") and (chosen_k is None or chosen_k.get("common"))) else 30
        has_verb_adj = 0 if any(p.startswith(("v1", "v5", "vs", "vk", "adj-i", "adj-na")) for p in pos_all) else 15
        has_ex_bonus = 0 if ex_jp else 10
        has_pitch = 0 if (surface, reading) in pitch_map or (surface, kata_to_hira(reading)) in pitch_map else 5
        score = no_vi_penalty + lvl_rank * 100 + is_common_bonus + has_verb_adj + has_ex_bonus + has_pitch

        candidates.append((score, {
            "id": f"jm_{w['id']}",
            "kanji": surface,
            "hiragana": reading,
            "romaji": kana_to_romaji(reading),
            "hanviet": derive_hanviet(surface, hv_map),
            "meaningVi": meaning_vi,
            "meaningEn": meaning_en,
            "wordType": word_type,
            "posTags": ",".join(pos_all[:5]),
            "level": jlpt if jlpt else "EXP",
            "pitchAccent": pitch_map.get((surface, reading), pitch_map.get((surface, kata_to_hira(reading)), -1)),
            "gairaigoOrigin": gairaigo,
            "exampleJp": ex_jp,
            "exampleVi": ex_vi,
            "freqRank": 0,
            "vocabId": None,
        }))

    candidates.sort(key=lambda x: (x[0], x[1]["id"]))
    rank = len(entries) + 1
    for _, item in candidates:
        if len(entries) >= MAX_DICT_ENTRIES:
            break
        key = (item["kanji"], item["hiragana"])
        if key in seen_keys:
            continue
        seen_keys.add(key)
        item["freqRank"] = rank
        rank += 1
        entries.append(item)

    return entries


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
    normalized = nfc_deep(obj)
    raw = json.dumps(normalized, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    compressed = gzip.compress(raw, compresslevel=9, mtime=0)
    path.write_bytes(compressed)
    return len(compressed)


def verify_packs() -> int:
    vocab_path = DATA_DIR / "vocab_data.json.gz"
    dict_path = DATA_DIR / "dict_core.json.gz"
    kanji_path = DATA_DIR / "kanji_joyo.json.gz"
    assert vocab_path.exists(), "Missing data/vocab_data.json.gz"
    assert dict_path.exists(), "Missing data/dict_core.json.gz"
    assert kanji_path.exists(), "Missing data/kanji_joyo.json.gz"
    vocab_data = json.loads(gzip.decompress(vocab_path.read_bytes()).decode("utf-8"))
    dict_data = json.loads(gzip.decompress(dict_path.read_bytes()).decode("utf-8"))
    kanji_data = json.loads(gzip.decompress(kanji_path.read_bytes()).decode("utf-8"))
    total_mb = (
        vocab_path.stat().st_size + dict_path.stat().st_size + kanji_path.stat().st_size
    ) / (1024 * 1024)
    print(f"[VERIFY] vocab_data.json.gz: {len(vocab_data)} entries ({vocab_path.stat().st_size / 1024:.1f} KB)")
    print(f"[VERIFY] dict_core.json.gz: {len(dict_data)} entries ({dict_path.stat().st_size / 1024:.1f} KB)")
    print(f"[VERIFY] kanji_joyo.json.gz: {len(kanji_data)} entries ({kanji_path.stat().st_size / 1024:.1f} KB)")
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
    k_vi_pct = 100.0 * k_vi / max(1, len(kanji_data))
    k_hv_pct = 100.0 * k_hv / max(1, len(kanji_data))

    en_leaks = [
        (e["kanji"], e.get("meaningVi", ""))
        for e in dict_data
        if e.get("meaningVi") and is_likely_english_gloss(e.get("meaningVi", ""), e.get("meaningEn", ""))
    ]
    print(f"[VERIFY] Dict meaningVi: {with_vi}/{len(dict_data)} ({vi_pct:.1f}%), EN leaks: {len(en_leaks)}, examples JP+VI: {with_ex}")
    if en_leaks:
        print(f"[VERIFY] Sample EN leaks: {en_leaks[:10]}")
    print(f"[VERIFY] Pitch accents: {with_pitch}, Gairaigo origins: {with_gairaigo}")
    print(
        f"[VERIFY] Kanji meaningVi: {k_vi}/{len(kanji_data)} ({k_vi_pct:.1f}%), "
        f"Han Viet: {k_hv}/{len(kanji_data)} ({k_hv_pct:.1f}%), KanjiVG strokes: {k_kvg}/{len(kanji_data)}"
    )

    assert len(vocab_data) == 7115, f"Expected 7115 vocab entries, got {len(vocab_data)}"
    assert len(dict_data) >= 20_000, f"Expected >= 20,000 dict entries, got {len(dict_data)}"
    assert vi_pct >= 95.0, f"Expected >= 95% Vietnamese dict coverage, got {vi_pct:.1f}%"
    assert len(en_leaks) <= 20, f"Too many English-in-VI leaks: {len(en_leaks)}"
    assert with_ex >= 2_000, f"Expected >= 2,000 JP+VI examples, got {with_ex}"
    assert len(kanji_data) == 2136, f"Expected 2136 Joyo Kanji, got {len(kanji_data)}"
    assert k_vi_pct >= 100.0, f"Expected 100% Kanji Vietnamese coverage, got {k_vi_pct:.1f}%"
    assert k_hv_pct >= 100.0, f"Expected 100% Kanji Han Viet coverage, got {k_hv_pct:.1f}%"
    assert k_kvg >= 2130, f"Expected >= 2130 KanjiVG stroke entries, got {k_kvg}"
    assert total_mb <= 4.5, f"Packs exceeded 4.5 MB budget: {total_mb:.2f} MB"

    # Strict v5.0 credibility assertions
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

    mojibake = [(e["id"], e["kanji"], e.get("meaningVi", "")) for e in dict_data if MOJIBAKE_RE.search(e.get("meaningVi", ""))]
    assert not mojibake, f"Mojibake found in dict_core meaningVi: {mojibake[:10]}"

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

    print("[VERIFY] 0 NFD, 0 dup IDs, 0 broken vocabId links, 7115/7115 synced, 0 Katakana 'Động từ', 0 mojibake, HV & translation checks OK!")
    print("[OK] Offline Vietnamese dictionary & Joyo KanjiVG packs verified!")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Build KotoJP offline Vietnamese dictionary & Kanji packs")
    parser.add_argument("--verify", action="store_true", help="Only verify existing packs")
    parser.add_argument("--refresh", action="store_true", help="Re-download source caches")
    args = parser.parse_args()

    if args.verify:
        return verify_packs()

    DATA_DIR.mkdir(parents=True, exist_ok=True)
    vocab_gz = DATA_DIR / "vocab_data.json.gz"
    if not vocab_gz.exists():
        raise FileNotFoundError(f"Missing canonical vocabulary pack: {vocab_gz}")
    vocab_items = json.loads(gzip.decompress(vocab_gz.read_bytes()).decode("utf-8-sig"))
    print(f"Loaded {len(vocab_items)} expanded curriculum vocabulary entries.")

    print("1/6 Loading KanjiDictVN, orme-jp VI & Hán Việt readings...")
    kvn_map = load_kanjidic_vn(refresh=args.refresh)
    orme_vi = load_orme_kanji_vi(refresh=args.refresh)
    neko_hv = load_neko_kanji_hv(refresh=args.refresh)
    hv_map = load_hanviet(vocab_items, neko_hv, kvn_map, refresh=args.refresh)
    print(f"    KanjiDictVN: {len(kvn_map)}, orme-jp VI: {len(orme_vi)}, Hán Việt: {len(hv_map)}")

    print("2/6 Loading JLPT N5-N1 level tags...")
    jlpt_map = load_jlpt_levels(refresh=args.refresh)

    print("3/6 Loading Kanjium pitch accents...")
    pitch_map = load_pitch_accents(refresh=args.refresh)
    print(f"    Loaded {len(pitch_map)} pitch accent entries.")

    print("4/6 Loading Vietnamese dictionary layers (meiiie N5-N1, JDict, JaViDic)...")
    neko_map = load_neko_vi_dict(refresh=args.refresh)
    jdict_map = load_jdict_vi_map(refresh=args.refresh)
    javidic_map = load_javidic_vi_map(refresh=args.refresh)
    print(f"    meiiie VI keys: {len(neko_map)}, JDict VI keys: {len(jdict_map)}, JaViDic VI keys: {len(javidic_map)}")

    print("5/6 Loading KanjiVG stroke order & building packs...")
    kvg_map = load_kanjivg_strokes(refresh=args.refresh)
    print(f"    Loaded KanjiVG strokes for {len(kvg_map)} characters.")
    kanji_pack = build_kanji_pack(hv_map, orme_vi, kvn_map, kvg_map, refresh=args.refresh)
    dict_pack = build_dict_pack(
        vocab_items, hv_map, jlpt_map, pitch_map,
        neko_map, jdict_map, javidic_map, refresh=args.refresh,
    )

    print("6/6 Writing compressed packs...")
    d_bytes = write_gzip_json(DATA_DIR / "dict_core.json.gz", dict_pack)
    k_bytes = write_gzip_json(DATA_DIR / "kanji_joyo.json.gz", kanji_pack)
    print(f"Wrote data/dict_core.json.gz ({d_bytes / 1024:.1f} KB, {len(dict_pack)} entries)")
    print(f"Wrote data/kanji_joyo.json.gz ({k_bytes / 1024:.1f} KB, {len(kanji_pack)} entries)")
    return verify_packs()


if __name__ == "__main__":
    raise SystemExit(main())
