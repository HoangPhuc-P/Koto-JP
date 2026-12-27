#!/usr/bin/env python3
"""
Build KotoJP offline Vietnamese JLPT N5-N1 Reading Comprehension (Dokkai) pack
-> data/reading_n5_n1.json.gz.

Contains 50 original, curated JLPT-style passages (10 per level N5-N1):
  - Notices, emails, memos, dialogues, diary entries, short essays, and opinion articles.
  - 2-3 comprehension questions per passage (>=110 total questions).
  - 100% Unicode NFC normalized, verified offline.
"""

from __future__ import annotations

import argparse
import gzip
import json
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA_DIR = ROOT / "data"
OUT_PATH = DATA_DIR / "reading_n5_n1.json.gz"

EXPECTED_LEVELS = ("N5", "N4", "N3", "N2", "N1")

PASSAGES: list[dict] = [
    # ==================== N5 (10) ====================
    {
        "id": "read_n5_01",
        "level": "N5",
        "titleJp": "日曜日の予定",
        "titleVi": "Kế hoạch ngày Chủ nhật",
        "passageJp": "今週の日曜日は、朝九時に起きて、友達と駅で会います。それから、一緒に図書館へ行って、日本語の勉強をします。昼は駅の近くのラーメン屋で食べます。午後は公園を散歩して、五時に家へ帰ります。",
        "passageFurigana": "今週[こんしゅう]の日曜日[にちようび]は、朝[あさ]九時[くじ]に起[お]きて、友達[ともだち]と駅[えき]で会[あ]います。それから、一緒[いっしょ]に図書館[としょかん]へ行[い]って、日本語[にほんご]の勉強[べんきょう]をします。昼[ひる]は駅[えき]の近[ちか]くのラーメン屋[や]で食[た]べます。午後[ごご]は公園[こうえん]を散歩[さんぽ]して、五時[ごじ]に家[いえ]へ帰[かえ]ります。",
        "translationVi": "Chủ nhật tuần này tôi sẽ dậy lúc 9 giờ sáng và gặp bạn ở nhà ga. Sau đó chúng tôi cùng đến thư viện học tiếng Nhật. Buổi trưa ăn ở quán mì ramen gần ga. Buổi chiều đi dạo công viên và 5 giờ về nhà.",
        "keyVocab": ["予定", "図書館", "勉強", "散歩"],
        "questions": [
            {
                "questionJp": "友達とどこで会いますか。",
                "questionVi": "Người viết gặp bạn ở đâu?",
                "options": ["駅", "図書館", "公園", "ラーメン屋"],
                "correctIndex": 0,
                "explanationVi": "Câu đầu nói rõ: 「友達と駅で会います。」 (Gặp bạn ở nhà ga)."
            },
            {
                "questionJp": "午後は何をしますか。",
                "questionVi": "Buổi chiều làm gì?",
                "options": ["日本語を勉強します", "ラーメンを食べます", "公園を散歩します", "買い物をします"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối ghi: 「午後は公園を散歩して、五時に家へ帰ります。」 (Buổi chiều đi dạo công viên)."
            },
            {
                "questionJp": "何時に家へ帰りますか。",
                "questionVi": "Mấy giờ về nhà?",
                "options": ["四時", "五時", "六時", "七時"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối ghi: 「五時に家へ帰ります。」"
            }
        ]
    },
    {
        "id": "read_n5_02",
        "level": "N5",
        "titleJp": "新しい部屋",
        "titleVi": "Căn phòng mới",
        "passageJp": "先週、新しいアパートに引っ越しました。部屋は少し小さいですが、とてもきれいです。駅まで歩いて五分ですから、便利です。近くに大きいスーパーと銀行があります。でも、夜は少し静かすぎるかもしれません。",
        "passageFurigana": "先週[せんしゅう]、新[あたら]しいアパートに引[ひ]っ越[こ]しました。部屋[へや]は少[すこ]し小[ちい]さいですが、とてもきれいです。駅[えき]まで歩[ある]いて五分[ごふん]ですから、便利[べんり]です。近[ちか]くに大[おお]きいスーパーと銀行[ぎんこう]があります。でも、夜[よる]は少[すこ]し静[しず]かすぎるかもしれません。",
        "translationVi": "Tuần trước tôi đã chuyển sang căn hộ mới. Phòng tuy hơi nhỏ nhưng rất sạch đẹp. Đi bộ ra ga chỉ mất 5 phút nên rất tiện. Gần đó có siêu thị lớn và ngân hàng. Tuy nhiên buổi tối có lẽ hơi yên tĩnh quá.",
        "keyVocab": ["引っ越し", "便利", "静か", "銀行"],
        "questions": [
            {
                "questionJp": "駅まで歩いてどのくらいかかりますか。",
                "questionVi": "Đi bộ đến ga mất bao lâu?",
                "options": ["三分", "五分", "十分", "十五分"],
                "correctIndex": 1,
                "explanationVi": "Trong bài ghi: 「駅まで歩いて五分ですから、便利です。」"
            },
            {
                "questionJp": "新しいアパートはどうですか。",
                "questionVi": "Căn hộ mới như thế nào?",
                "options": ["大きくてうるさいです", "古くて不便です", "少し小さいですがきれいです", "駅の遠くにあります"],
                "correctIndex": 2,
                "explanationVi": "Bài viết nêu: 「部屋は少し小さいですが、とてもきれいです。」"
            }
        ]
    },
    {
        "id": "read_n5_03",
        "level": "N5",
        "titleJp": "スーパーのメモ",
        "titleVi": "Ghi chú đi siêu thị",
        "passageJp": "けんたさんへ\n今日、帰りが六時になります。冷蔵庫に牛乳と卵がありませんから、買ってきてください。りんごを三つとパンもお願いします。お金はテーブルの青い箱の中にあります。ありがとう。母より",
        "passageFurigana": "けんたさんへ\n今日[きょう]、帰[かえ]りが六時[ろくじ]になります。冷蔵庫[れいぞうこ]に牛乳[ぎゅうにゅう]と卵[たまご]がありませんから、買[か]ってきてください。りんごを三[みっ]つとパンもお願[ねが]いします。お金[かね]はテーブルの青[あお]い箱[はこ]の中[なか]にあります。ありがとう。母[はは]より",
        "translationVi": "Gửi Kenta,\nHôm nay mẹ về lúc 6 giờ. Trong tủ lạnh hết sữa và trứng rồi nên con mua giúp mẹ nhé. Mua thêm 3 quả táo và bánh mì nữa nhé. Tiền để trong cái hộp màu xanh trên bàn. Cảm ơn con. Mẹ.",
        "keyVocab": ["冷蔵庫", "牛乳", "卵", "箱"],
        "questions": [
            {
                "questionJp": "けんたさんは何を買いますか。",
                "questionVi": "Kenta cần mua gì?",
                "options": ["牛乳、卵、りんご、パン", "牛乳と魚とパン", "卵とみかんと水", "りんごと野菜だけ"],
                "correctIndex": 0,
                "explanationVi": "Mẹ nhờ mua sữa (牛乳), trứng (卵), 3 quả táo (りんご) và bánh mì (パン)."
            },
            {
                "questionJp": "お金はどこにありますか。",
                "questionVi": "Tiền ở đâu?",
                "options": ["冷蔵庫の上", "かばんの中", "テーブルの青い箱の中", "母の部屋"],
                "correctIndex": 2,
                "explanationVi": "Câu áp chót ghi rõ: 「お金はテーブルの青い箱の中にあります。」"
            }
        ]
    },
    {
        "id": "read_n5_04",
        "level": "N5",
        "titleJp": "私の家族",
        "titleVi": "Gia đình của tôi",
        "passageJp": "私の家族は四人です。父は銀行員で、毎日電車で会社へ行きます。母は家で料理や掃除をしています。兄は大学生で、英語を勉強しています。私は高校生で、サッカーが好きです。日曜日はみんなで晩ご飯を食べます。",
        "passageFurigana": "私[わたし]の家族[かぞく]は四人[よにん]です。父[ちち]は銀行員[ぎんこういん]で、毎日[まいにち]電車[でんしゃ]で会社[かいしゃ]へ行[い]きます。母[はは]は家[いえ]で料理[りょうり]や掃除[そうじ]をしています。兄[あに]は大学生[だいがくせい]で、英語[えいご]を勉強[べんきょう]しています。私[わたし]は高校生[こうこうせい]で、サッカーが好[す]きです。日曜日[にちようび]はみんなで晩[ばん]ご飯[はん]を食[た]べます。",
        "translationVi": "Gia đình tôi có 4 người. Bố là nhân viên ngân hàng, ngày nào cũng đi làm bằng tàu điện. Mẹ ở nhà nấu ăn và dọn dẹp. Anh trai là sinh viên đại học, đang học tiếng Anh. Tôi là học sinh cấp 3, thích bóng đá. Chủ nhật cả nhà cùng ăn tối.",
        "keyVocab": ["家族", "銀行員", "大学生", "掃除"],
        "questions": [
            {
                "questionJp": "お父さんの仕事は何ですか。",
                "questionVi": "Nghề nghiệp của bố là gì?",
                "options": ["先生", "医者", "銀行員", "学生"],
                "correctIndex": 2,
                "explanationVi": "Câu thứ hai nói rõ: 「父は銀行員で」."
            },
            {
                "questionJp": "お兄さんは何を勉強していますか。",
                "questionVi": "Anh trai đang học gì?",
                "options": ["日本語", "英語", "数学", "音楽"],
                "correctIndex": 1,
                "explanationVi": "Bài viết nêu: 「兄は大学生で、英語を勉強しています。」"
            }
        ]
    },
    {
        "id": "read_n5_05",
        "level": "N5",
        "titleJp": "レストランのお知らせ",
        "titleVi": "Thông báo của nhà hàng",
        "passageJp": "レストラン「さくら」のお知らせ\n月曜日から金曜日：十一時半から九時まで\n土曜日と日曜日：十時から十時まで\n休み：水曜日\nランチ（十一時半から二時まで）は、カレーが七百円です。学生は五百円になります。学生証を見せてください。",
        "passageFurigana": "レストラン「さくら」のお知[し]らせ\n月曜日[げつようび]から金曜日[きんようび]：十一時半[じゅういちじはん]から九時[くじ]まで\n土曜日[どようび]と日曜日[にちようび]：十時[じゅうじ]から十時[じゅうじ]まで\n休[やす]み：水曜日[すいようび]\nランチ（十一時半[じゅういちじはん]から二時[にじ]まで）は、カレーが七百円[ななひゃくえん]です。学生[がくせい]は五百円[ごひゃくえん]になります。学生証[がくせいしょう]を見[み]せてください。",
        "translationVi": "Thông báo nhà hàng Sakura:\nThứ Hai đến thứ Sáu: 11h30 đến 21h00.\nThứ Bảy và Chủ nhật: 10h00 đến 22h00.\nNgày nghỉ: Thứ Tư.\nSuất trưa (11h30 đến 14h00): Cà ri giá 700 yên. Học sinh/sinh viên giảm còn 500 yên (vui lòng xuất trình thẻ sinh viên).",
        "keyVocab": ["休み", "学生証", "見せて", "水曜日"],
        "questions": [
            {
                "questionJp": "この店は何曜日に休みますか。",
                "questionVi": "Quán này nghỉ vào thứ mấy?",
                "options": ["月曜日", "水曜日", "土曜日", "日曜日"],
                "correctIndex": 1,
                "explanationVi": "Thông báo ghi: 「休み：水曜日」."
            },
            {
                "questionJp": "学生が十二時にカレーを食べます。いくらですか。",
                "questionVi": "Học sinh ăn cà ri lúc 12 giờ thì bao nhiêu tiền?",
                "options": ["三百円", "五百円", "七百円", "一千円"],
                "correctIndex": 1,
                "explanationVi": "12 giờ thuộc khung giờ ăn trưa và học sinh được giảm còn 500 yên."
            },
            {
                "questionJp": "土曜日は何時に開きますか。",
                "questionVi": "Thứ Bảy quán mở cửa lúc mấy giờ?",
                "options": ["九時", "十時", "十一時", "十一時半"],
                "correctIndex": 1,
                "explanationVi": "Thông báo ghi: 「土曜日と日曜日：十時から十時まで」."
            }
        ]
    },
    {
        "id": "read_n5_06",
        "level": "N5",
        "titleJp": "昨日の買い物",
        "titleVi": "Buổi mua sắm hôm qua",
        "passageJp": "昨日は雨でしたから、デパートへバスで行きました。デパートは人が多かったです。私は白いシャツと黒い靴を買いました。シャツは三千円で、靴は四千円でした。高かったですが、とても気に入っています。",
        "passageFurigana": "昨日[きのう]は雨[あめ]でしたから、デパートへバスで行[い]きました。デパートは人[ひと]が多[おお]かったです。私[わたし]は白[しろ]いシャツと黒[くろ]い靴[くつ]を買[か]いました。シャツは三千円[さんぜんえん]で、靴[くつ]は四千円[よんせんえん]でした。高[たか]かったですが、とても気[き]に入[い]っています。",
        "translationVi": "Hôm qua trời mưa nên tôi đi xe buýt tới trung tâm thương mại. Ở đó rất đông người. Tôi đã mua một chiếc áo sơ mi trắng và đôi giày đen. Áo giá 3.000 yên, giày giá 4.000 yên. Tuy đắt nhưng tôi rất ưng ý.",
        "keyVocab": ["デパート", "シャツ", "靴", "気に入って"],
        "questions": [
            {
                "questionJp": "昨日、どうやってデパートへ行きましたか。",
                "questionVi": "Hôm qua người viết đi tới trung tâm thương mại bằng gì?",
                "options": ["電車", "バス", "自転車", "歩いて"],
                "correctIndex": 1,
                "explanationVi": "Câu đầu ghi: 「デパートへバスで行きました。」"
            },
            {
                "questionJp": "全部でいくら使いましたか。",
                "questionVi": "Tổng cộng đã tiêu hết bao nhiêu tiền?",
                "options": ["三千円", "四千円", "七千円", "八千円"],
                "correctIndex": 2,
                "explanationVi": "Áo 3.000 yên + giày 4.000 yên = 7.000 yên (七千円)."
            }
        ]
    },
    {
        "id": "read_n5_07",
        "level": "N5",
        "titleJp": "誕生日のパーティー",
        "titleVi": "Bữa tiệc sinh nhật",
        "passageJp": "来週の土曜日はマリアさんの誕生日です。学校の友達六人でパーティーをします。私がケーキを作ります。たなかさんは飲み物を買います。プレゼントはみんなでかわいい時計を買いました。マリアさんが喜ぶと思います。",
        "passageFurigana": "来週[らいしゅう]の土曜日[どようび]はマリアさんの誕生日[たんじょうび]です。学校[がっこう]の友達[ともだち]六人[ろくにん]でパーティーをします。私[わたし]がケーキを作[つく]ります。たなかさんは飲[の]み物[もの]を買[か]います。プレゼントはみんなでかわいい時計[とけい]を買[か]いました。マリアさんが喜[よろこ]ぶと思[おも]います。",
        "translationVi": "Thứ Bảy tuần sau là sinh nhật của Maria. Sáu người bạn ở trường sẽ tổ chức tiệc. Tôi sẽ làm bánh kem. Tanaka sẽ mua đồ uống. Quà tặng cả nhóm cùng mua một chiếc đồng hồ dễ thương. Tôi nghĩ Maria sẽ vui lắm.",
        "keyVocab": ["誕生日", "飲み物", "時計", "喜ぶ"],
        "questions": [
            {
                "questionJp": "私はパーティーのために何をしますか。",
                "questionVi": "Người viết sẽ làm gì cho bữa tiệc?",
                "options": ["飲み物を買います", "ケーキを作ります", "歌を歌います", "写真をとります"],
                "correctIndex": 1,
                "explanationVi": "Bài viết nêu: 「私がケーキを作ります。」"
            },
            {
                "questionJp": "マリアさんへのプレゼントは何ですか。",
                "questionVi": "Món quà dành cho Maria là gì?",
                "options": ["本", "花", "時計", "かばん"],
                "correctIndex": 2,
                "explanationVi": "Câu áp chót ghi: 「プレゼントはみんなでかわいい時計を買いました。」"
            }
        ]
    },
    {
        "id": "read_n5_08",
        "level": "N5",
        "titleJp": "犬のポチ",
        "titleVi": "Chú chó Pochi",
        "passageJp": "私の家に「ポチ」という犬がいます。まだ一歳で、とても元気です。毎日朝六時に私を起こします。それから、三十分ぐらい一緒に走ります。ポチはお肉が好きですが、野菜はあまり食べません。",
        "passageFurigana": "私[わたし]の家[いえ]に「ポチ」という犬[いぬ]がいます。まだ一歳[いっさい]で、とても元気[げんき]です。毎日[まいにち]朝[あさ]六時[ろくじ]に私[わたし]を起[お]こします。それから、三十分[さんじゅっぷん]ぐらい一緒[いっしょ]に走[はし]ります。ポチはお肉[にく]が好[す]きですが、野菜[やさい]はあまり食[た]べません。",
        "translationVi": "Nhà tôi có nuôi một chú chó tên Pochi. Nó mới một tuổi và rất khỏe mạnh. Sáng nào lúc 6 giờ nó cũng đánh thức tôi dậy. Sau đó hai đứa cùng chạy bộ khoảng 30 phút. Pochi thích ăn thịt nhưng hầu như không ăn rau.",
        "keyVocab": ["元気", "起こします", "お肉", "野菜"],
        "questions": [
            {
                "questionJp": "ポチは何時に私を起こしますか。",
                "questionVi": "Pochi đánh thức người viết lúc mấy giờ?",
                "options": ["五時", "六時", "七時", "八時"],
                "correctIndex": 1,
                "explanationVi": "Trong bài ghi: 「毎日朝六時に私を起こします。」"
            },
            {
                "questionJp": "ポチについて正しいのはどれですか。",
                "questionVi": "Điều nào đúng về Pochi?",
                "options": ["野菜が大好きです", "もう十歳です", "お肉が好きです", "あまり走りません"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối xác nhận: 「ポチはお肉が好きですが、野菜はあまり食べません。」"
            }
        ]
    },
    {
        "id": "read_n5_09",
        "level": "N5",
        "titleJp": "学校の授業",
        "titleVi": "Giờ học ở trường",
        "passageJp": "私の日本語の授業は九時から十二時までです。先生がいつも優しく教えてくれます。漢字は難しいですが、少しずつ分かるようになりました。クラスにはベトナム人、タイ人、韓国人がいます。休み時間にいろいろな国の話をします。",
        "passageFurigana": "私[わたし]の日本語[にほんご]の授業[じゅぎょう]は九時[くじ]から十二時[じゅうにじ]までです。先生[せんせい]がいつも優[やさ]しく教[おし]えてくれます。漢字[かんじ]は難[むずか]しいですが、少[すこ]しずつ分[わ]かるようになりました。クラスにはベトナム人[じん]、タイ人[じん]、韓国人[かんこくじん]がいます。休[やす]み時間[じかん]にいろいろな国[くに]の話[はなし]をします。",
        "translationVi": "Giờ học tiếng Nhật của tôi từ 9 giờ đến 12 giờ. Cô giáo luôn giảng dạy dịu dàng. Kanji tuy khó nhưng tôi đã dần dần hiểu được. Trong lớp có bạn người Việt, người Thái, người Hàn. Giờ ra chơi chúng tôi kể chuyện về nhiều nước.",
        "keyVocab": ["授業", "優しく", "難しい", "休み時間"],
        "questions": [
            {
                "questionJp": "日本語の授業は何時間ですか。",
                "questionVi": "Giờ học tiếng Nhật kéo dài mấy tiếng?",
                "options": ["二時間", "三時間", "四時間", "五時間"],
                "correctIndex": 1,
                "explanationVi": "Từ 9 giờ đến 12 giờ là 3 tiếng (三時間)."
            },
            {
                "questionJp": "休み時間に何をしますか。",
                "questionVi": "Giờ ra chơi họ làm gì?",
                "options": ["図書館で寝ます", "国の話をします", "サッカーをします", "漢字を書きます"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối ghi: 「休み時間にいろいろな国の話をします。」"
            }
        ]
    },
    {
        "id": "read_n5_10",
        "level": "N5",
        "titleJp": "夏休みの旅行",
        "titleVi": "Chuyến du lịch nghỉ hè",
        "passageJp": "来月の夏休みに、家族で沖縄へ行きます。飛行機で二時間半ぐらいかかります。沖縄の海は青くて、とてもきれいだそうです。私は海で泳いで、おいしい魚を食べたいです。お土産に沖縄のお菓子を買うつもりです。",
        "passageFurigana": "来月[らいげつ]の夏休[なつやす]みに、家族[かぞく]で沖縄[おきなわ]へ行[い]きます。飛行機[ひこうき]で二時間半[にじかんはん]ぐらいかかります。沖縄[おきなわ]の海[うみ]は青[あお]くて、とてもきれいだそうです。私[わたし]は海[うみ]で泳[およ]いで、おいしい魚[さかな]を食[た]べたいです。お土産[みやげ]に沖縄[おきなわ]のお菓子[かし]を買[か]うつもりです。",
        "translationVi": "Kỳ nghỉ hè tháng sau tôi sẽ đi Okinawa cùng gia đình. Đi máy bay mất khoảng 2 tiếng rưỡi. Nghe nói biển Okinawa xanh và đẹp lắm. Tôi muốn bơi ở biển và ăn cá ngon. Tôi định mua bánh kẹo Okinawa về làm quà.",
        "keyVocab": ["夏休み", "飛行機", "泳いで", "お土産"],
        "questions": [
            {
                "questionJp": "沖縄までどうやって行きますか。",
                "questionVi": "Đi Okinawa bằng phương tiện gì?",
                "options": ["電車", "船", "飛行機", "バス"],
                "correctIndex": 2,
                "explanationVi": "Bài viết nêu: 「飛行機で二時間半ぐらいかかります。」"
            },
            {
                "questionJp": "お土産に何を買いますか。",
                "questionVi": "Sẽ mua gì làm quà?",
                "options": ["魚", "シャツ", "お菓子", "写真"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối ghi: 「お土産に沖縄のお菓子を買うつもりです。」"
            }
        ]
    },

    # ==================== N4 (10) ====================
    {
        "id": "read_n4_01",
        "level": "N4",
        "titleJp": "アルバイトの連絡",
        "titleVi": "Email báo về ca làm thêm",
        "passageJp": "佐藤店長\nお疲れ様です。リーです。来週の火曜日ですが、大学で大事なテストがあるため、休ませていただきたいです。代わりに木曜日の夜に入ることはできますか。ご迷惑をおかけして申し訳ありません。よろしくお願いいたします。",
        "passageFurigana": "佐藤[さとう]店長[てんちょう]\nお疲[つか]れ様[さま]です。リーです。来週[らいしゅう]の火曜日[かようび]ですが、大学[だいがく]で大事[だいじ]なテストがあるため、休[やす]ませていただきたいです。代[か]わりに木曜日[もくようび]の夜[よる]に入[はい]ることはできますか。ご迷惑[めいわく]をおかけして申[もう]し訳[わけ]ありません。よろしくお願[ねが]いいたします。",
        "translationVi": "Gửi quản lý Sato,\nChào anh, em là Lee. Thứ Ba tuần sau vì trường đại học có kỳ thi quan trọng nên em xin phép nghỉ ạ. Thay vào đó em có thể làm bù vào tối thứ Năm được không ạ? Em xin lỗi vì đã làm phiền. Mong anh thông cảm.",
        "keyVocab": ["店長", "代わり", "迷惑", "申し訳ありません"],
        "questions": [
            {
                "questionJp": "リーさんはどうして火曜日に休みますか。",
                "questionVi": "Tại sao Lee xin nghỉ thứ Ba?",
                "options": ["風邪をひいたから", "旅行へ行くから", "テストがあるから", "家族が来るから"],
                "correctIndex": 2,
                "explanationVi": "Email nói rõ: 「大学で大事なテストがあるため」."
            },
            {
                "questionJp": "リーさんは代わりにいつ働きたいですか。",
                "questionVi": "Lee muốn làm bù vào khi nào?",
                "options": ["月曜日の朝", "水曜日の昼", "木曜日の夜", "金曜日の夜"],
                "correctIndex": 2,
                "explanationVi": "Câu tiếp theo hỏi: 「代わりに木曜日の夜に入ることはできますか。」"
            },
            {
                "questionJp": "このメールは誰に送りましたか。",
                "questionVi": "Email này gửi cho ai?",
                "options": ["大学の先生", "佐藤店長", "友達", "家族"],
                "correctIndex": 1,
                "explanationVi": "Dòng đầu tiên ghi rõ: 「佐藤店長」."
            }
        ]
    },
    {
        "id": "read_n4_02",
        "level": "N4",
        "titleJp": "健康のための習慣",
        "titleVi": "Thói quen vì sức khỏe",
        "passageJp": "最近、私は運動不足だったので、毎日会社から家まで一駅歩くことにしました。最初は少し疲れましたが、一か月続けたら、体が軽くなってきました。夜もよく眠れるようになりました。これからも雨の日以外は続けようと思っています。",
        "passageFurigana": "最近[さいきん]、私[わたし]は運動不足[うんどうぶそく]だったので、毎日[まいにち]会社[かいしゃ]から家[いえ]まで一駅[ひとえき]歩[ある]くことにしました。最初[さいしょ]は少[すこ]し疲[つか]れましたが、一[いっ]か月[げつ]続[つづ]けたら、体[からだ]が軽[かる]くなってきました。夜[よる]もよく眠[ねむ]れるようになりました。これからも雨[あめ]の日[ひ]以外[いがい]は続[つづ]けようと思[おも]っています。",
        "translationVi": "Dạo gần đây vì thiếu vận động nên tôi quyết định đi bộ một ga tàu trên đường từ công ty về nhà. Ban đầu hơi mệt nhưng duy trì một tháng thì cơ thể nhẹ nhàng hẳn. Đêm cũng ngủ ngon hơn. Từ nay tôi vẫn sẽ tiếp tục trừ những ngày trời mưa.",
        "keyVocab": ["運動不足", "続けたら", "眠れる", "以外"],
        "questions": [
            {
                "questionJp": "どうして歩くことにしましたか。",
                "questionVi": "Tại sao người viết quyết định đi bộ?",
                "options": ["電車が高いから", "運動不足だったから", "駅が遠いから", "友達に誘われたから"],
                "correctIndex": 1,
                "explanationVi": "Câu đầu ghi: 「運動不足だったので」."
            },
            {
                "questionJp": "一か月歩いた後、どうなりましたか。",
                "questionVi": "Sau một tháng đi bộ, chuyện gì xảy ra?",
                "options": ["毎日風邪をひいた", "すぐ疲れるようになった", "体が軽くなりよく眠れた", "歩くのが嫌になった"],
                "correctIndex": 2,
                "explanationVi": "Người viết cảm nhận: 「体が軽くなってきました。夜もよく眠れるようになりました。」"
            }
        ]
    },
    {
        "id": "read_n4_03",
        "level": "N4",
        "titleJp": "忘れ物の届け出",
        "titleVi": "Báo đồ thất lạc",
        "passageJp": "昨日の夕方、図書館に黒い傘を忘れてしまいました。今朝、取りに行ったら、まだ届いていませんでした。係の人は「もし見つかったら、電話で連絡しますから、名前と電話番号を書いておいてください」と言いました。明日もう一度聞いてみるつもりです。",
        "passageFurigana": "昨日[きのう]の夕方[ゆうがた]、図書館[としょかん]に黒[くろ]い傘[かさ]を忘[わす]れてしまいました。今朝[けさ]、取[と]りに行[い]ったら、まだ届[とど]いていませんでした。係[かかり]の人[ひと]は「もし見[み]つかったら、電話[でんわ]で連絡[れんらく]しますから、名前[なまえ]と電話番号[でんわばんごう]を書[か]いておいてください」と言[い]いました。明日[あした]もう一[いち]度[ど]聞[き]いてみるつもりです。",
        "translationVi": "Chiều hôm qua tôi lỡ quên chiếc ô màu đen ở thư viện. Sáng nay tôi tới lấy thì chưa thấy ai nộp lại. Nhân viên bảo: 'Nếu tìm thấy chúng tôi sẽ gọi điện báo, bạn ghi sẵn tên và số điện thoại nhé.' Ngày mai tôi định hỏi lại lần nữa.",
        "keyVocab": ["夕方", "届いて", "係の人", "連絡"],
        "questions": [
            {
                "questionJp": "何をどこに忘れましたか。",
                "questionVi": "Người viết đã quên gì và ở đâu?",
                "options": ["本を駅に", "黒い傘を図書館に", "財布をバスに", "時計を公園に"],
                "correctIndex": 1,
                "explanationVi": "Câu đầu ghi: 「図書館に黒い傘を忘れてしまいました。」"
            },
            {
                "questionJp": "係の人は何と言いましたか。",
                "questionVi": "Nhân viên thư viện đã nói gì?",
                "options": ["もうありません", "名前と電話番号を書いておいてください", "お金を払ってください", "警察へ行ってください"],
                "correctIndex": 1,
                "explanationVi": "Nhân viên yêu cầu ghi tên và số điện thoại để tiện liên lạc khi tìm thấy."
            }
        ]
    },
    {
        "id": "read_n4_04",
        "level": "N4",
        "titleJp": "日本のゴミ分別",
        "titleVi": "Phân loại rác ở Nhật",
        "passageJp": "日本に住み始めたとき、一番大変だったのはゴミの出し方でした。燃えるゴミ、燃えないゴミ、ペットボトルなどを分けなければなりません。しかも、曜日も決まっています。でも、近所の人に親切に教えてもらって、今ではすっかり慣れました。",
        "passageFurigana": "日本[にほん]に住[す]み始[はじ]めたとき、一番[いちばん]大変[たいへん]だったのはゴミの出[だ]し方[かた]でした。燃[も]えるゴミ、燃[も]えないゴミ、ペットボトルなどを分[わ]けなければなりません。しかも、曜日[ようび]も決[き]まっています。でも、近所[きんじょ]の人[ひと]に親切[しんせつ]に教[おし]えてもらって、今[いま]ではすっかり慣[な]れました。",
        "translationVi": "Khi mới sang sống ở Nhật, điều vất vả nhất là cách bỏ rác. Phải phân loại rác cháy được, không cháy được, chai nhựa... Hơn nữa ngày vứt cũng cố định. Nhưng nhờ hàng xóm chỉ dẫn nhiệt tình nên giờ tôi đã quen hẳn rồi.",
        "keyVocab": ["出し方", "燃えるゴミ", "近所", "慣れました"],
        "questions": [
            {
                "questionJp": "日本に住み始めたとき、何が大変でしたか。",
                "questionVi": "Khi mới sống ở Nhật, điều gì vất vả nhất?",
                "options": ["日本語の勉強", "ゴミの出し方", "電車の乗り方", "料理を作ること"],
                "correctIndex": 1,
                "explanationVi": "Câu đầu ghi: 「一番大変だったのはゴミの出し方でした。」"
            },
            {
                "questionJp": "誰がゴミの出し方を教えてくれましたか。",
                "questionVi": "Ai đã hướng dẫn cách vứt rác?",
                "options": ["学校の先生", "会社の上司", "近所の人", "友達の兄"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối ghi: 「近所の人に親切に教えてもらって」."
            }
        ]
    },
    {
        "id": "read_n4_05",
        "level": "N4",
        "titleJp": "料理教室の案内",
        "titleVi": "Thông báo lớp học nấu ăn",
        "passageJp": "初めての方のための和食教室\n日時：五月十日（土）午後一時〜四時\n場所：市役所二階キッチン\n作るもの：みそ汁、卵焼き、肉じゃが\n持ち物：エプロン、タオル\n参加費：千円（材料費込み）。申し込みは前日までに電話でお願いします。",
        "passageFurigana": "初[はじ]めての方[かた]のための和食[わしょく]教室[きょうしつ]\n日時[にちじ]：五月[ごがつ]十日[とおか]（土[ど]）午後[ごご]一時[いちじ]〜四時[よじ]\n場所[ばしょ]：市役所[しやくしょ]二階[にかい]キッチン\n作[つく]るもの：みそ汁[しる]、卵焼[たまごや]き、肉[にく]じゃが\n持[も]ち物[もの]：エプロン、タオル\n参加費[さんかひ]：千円[せんえん]（材料費[ざいりょうひ]込[こ]み）。申[もう]し込[こ]みは前日[ぜんじつ]までに電話[でんわ]でお願[ねが]いします。",
        "translationVi": "Lớp học món Nhật cho người mới bắt đầu.\nThời gian: Thứ Bảy 10/5, 13h–16h.\nĐịa điểm: Bếp tầng 2 tòa thị chính.\nMón ăn: Súp miso, trứng cuộn, thịt kho khoai tây.\nĐồ cần mang: Tạp dề, khăn.\nLệ phí: 1.000 yên (gồm tiền nguyên liệu). Đăng ký qua điện thoại trước 1 ngày.",
        "keyVocab": ["和食", "持ち物", "参加費", "申し込み"],
        "questions": [
            {
                "questionJp": "参加する人が持って行くものは何ですか。",
                "questionVi": "Người tham gia cần mang theo gì?",
                "options": ["野菜と肉", "エプロンとタオル", "お皿とはし", "ノートだけ"],
                "correctIndex": 1,
                "explanationVi": "Mục 持ち物 ghi: エプロン、タオル."
            },
            {
                "questionJp": "申し込みはいつまでにしますか。",
                "questionVi": "Cần đăng ký chậm nhất khi nào?",
                "options": ["当日", "前日まで", "一週間前まで", "いつでもいい"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối ghi: 「申し込みは前日までに電話でお願いします。」"
            },
            {
                "questionJp": "教室の場所はどこですか。",
                "questionVi": "Lớp học tổ chức ở đâu?",
                "options": ["図書館一階", "市役所二階キッチン", "小学校の教室", "公園の横"],
                "correctIndex": 1,
                "explanationVi": "Mục 場所 ghi: 「市役所二階キッチン」."
            }
        ]
    },
    {
        "id": "read_n4_06",
        "level": "N4",
        "titleJp": "電車での親切",
        "titleVi": "Lòng tốt trên tàu điện",
        "passageJp": "今朝、電車がとても混んでいました。私は大きい荷物を持って立っていました。すると、前に座っていた女の人が「よろしければ、どうぞ」と言って席を譲ってくれました。うれしかったですが、すぐ次の駅で降りたので、「大丈夫です。ありがとうございます」と答えました。",
        "passageFurigana": "今朝[けさ]、電車[でんしゃ]がとても混[こ]んでいました。私[わたし]は大[おお]きい荷物[にもつ]を持[も]って立[た]っていました。すると、前[まえ]に座[すわ]っていた女[おんな]の人[ひと]が「よろしければ、どうぞ」と言[い]って席[せき]を譲[ゆず]ってくれました。うれしかったですが、すぐ次[つぎ]の駅[えき]で降[お]りたので、「大丈夫[だいじょうぶ]です。ありがとうございます」と答[こた]えました。",
        "translationVi": "Sáng nay tàu điện rất đông. Tôi ôm hành lý to đứng. Lúc đó một chị ngồi phía trước nói 'Nếu anh không ngại thì xin mời ngồi' rồi nhường ghế cho tôi. Tôi rất vui nhưng vì ngay ga sau đã xuống nên đáp 'Không sao đâu ạ, cảm ơn chị.'",
        "keyVocab": ["混んで", "荷物", "席", "譲って"],
        "questions": [
            {
                "questionJp": "女の人は何をしてくれましたか。",
                "questionVi": "Người phụ nữ đã làm gì giúp?",
                "options": ["荷物を持ってくれました", "席を譲ってくれました", "道を教えてくれました", "切符を買ってくれました"],
                "correctIndex": 1,
                "explanationVi": "Trong bài ghi: 「席を譲ってくれました。」"
            },
            {
                "questionJp": "私はどうして座りませんでしたか。",
                "questionVi": "Tại sao người viết không ngồi?",
                "options": ["足がいたかったから", "次の駅で降りたから", "いすが汚かったから", "急いでいなかったから"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối giải thích: 「すぐ次の駅で降りたので」."
            }
        ]
    },
    {
        "id": "read_n4_07",
        "level": "N4",
        "titleJp": "台風の日",
        "titleVi": "Ngày bão",
        "passageJp": "天気予報によると、今日の午後は強い台風が来るそうです。午前中のうちに、スーパーで水とパンを買っておきました。ベランダの植木鉢も家の中に入れました。電車が止まるかもしれないので、今日は会社へは行かないで、家で仕事をすることにしました。",
        "passageFurigana": "天気予報[てんきよほう]によると、今日[きょう]の午後[ごご]は強[つよ]い台風[たいふう]が来[く]るそうです。午前中[ごぜんちゅう]のうちに、スーパーで水[みず]とパンを買[か]っておきました。ベランダの植木鉢[うえきばち]も家[いえ]の中[なか]に入[い]れました。電車[でんしゃ]が止[と]まるかもしれないので、今日[きょう]は会社[かいしゃ]へは行[い]かないで、家[いえ]で仕事[しごと]をすることにしました。",
        "translationVi": "Theo dự báo thời tiết, nghe nói chiều nay bão mạnh sẽ đổ bộ. Từ buổi sáng tôi đã mua sẵn nước và bánh mì ở siêu thị. Tôi cũng cất chậu cây ở ban công vào trong nhà. Vì tàu điện có thể ngừng chạy nên hôm nay tôi quyết định làm việc tại nhà.",
        "keyVocab": ["天気予報", "台風", "植木鉢", "止まる"],
        "questions": [
            {
                "questionJp": "午前中にどんな準備をしましたか。",
                "questionVi": "Buổi sáng đã chuẩn bị những gì?",
                "options": ["車を洗いました", "水とパンを買って植木鉢を中に入れました", "友達を呼びました", "銀行へ行きました"],
                "correctIndex": 1,
                "explanationVi": "Người viết mua nước, bánh mì và đưa chậu cây vào trong nhà."
            },
            {
                "questionJp": "どうして家で仕事をすることにしましたか。",
                "questionVi": "Tại sao quyết định làm việc ở nhà?",
                "options": ["熱があるから", "電車が止まるかもしれないから", "休みの日だから", "パソコンが壊れたから"],
                "correctIndex": 1,
                "explanationVi": "Bài nêu rõ: 「電車が止まるかもしれないので」."
            }
        ]
    },
    {
        "id": "read_n4_08",
        "level": "N4",
        "titleJp": "温泉旅行の思い出",
        "titleVi": "Kỷ niệm đi suối nước nóng",
        "passageJp": "先週の休み、大学の友達と箱根の温泉に行きました。外は雪が少し降っていましたが、温泉に入ると体が芯まで温まりました。夜は浴衣を着て、おいしい和食を食べながら遅くまでおしゃべりをしました。本当にいい思い出になりました。",
        "passageFurigana": "先週[せんしゅう]の休[やす]み、大学[だいがく]の友達[ともだち]と箱根[はこね]の温泉[おんせん]に行[い]きました。外[そと]は雪[ゆき]が少[すこ]し降[ふ]っていましたが、温泉[おんせん]に入[はい]ると体[からだ]が芯[しん]まで温[あたた]まりました。夜[よる]は浴衣[ゆかた]を着[き]て、おいしい和食[わしょく]を食[た]べながら遅[おそ]くまでおしゃべりをしました。本当[ほんとう]にいい思[おも]い出[で]になりました。",
        "translationVi": "Kỳ nghỉ tuần trước tôi cùng bạn đại học đi suối nước nóng Hakone. Bên ngoài tuyết rơi nhẹ nhưng ngâm mình vào suối nóng là ấm tận bên trong. Buổi tối chúng tôi mặc yukata, vừa ăn món Nhật ngon vừa trò chuyện tới khuya. Thật là kỷ niệm đẹp.",
        "keyVocab": ["温泉", "温まりました", "浴衣", "思い出"],
        "questions": [
            {
                "questionJp": "箱根の天気はどうでしたか。",
                "questionVi": "Thời tiết ở Hakone thế nào?",
                "options": ["強風でした", "雪が少し降っていました", "とても暑かったです", "大雨でした"],
                "correctIndex": 1,
                "explanationVi": "Trong bài ghi: 「外は雪が少し降っていましたが」."
            },
            {
                "questionJp": "夜は何をしましたか。",
                "questionVi": "Buổi tối họ đã làm gì?",
                "options": ["山に登りました", "和食を食べながら話しました", "早く寝ました", "買い物をしました"],
                "correctIndex": 1,
                "explanationVi": "Câu áp chót ghi: 「おいしい和食を食べながら遅くまでおしゃべりをしました。」"
            }
        ]
    },
    {
        "id": "read_n4_09",
        "level": "N4",
        "titleJp": "病院の受付で",
        "titleVi": "Tại quầy tiếp đón bệnh viện",
        "passageJp": "田中クリニックからのお知らせ\n今月から予約の方法が変わりました。前は電話だけでしたが、今はインターネットでも予約できます。ただし、熱がある方や初めて来る方は、先にお電話でご相談ください。保険証を忘れないようにお持ちください。",
        "passageFurigana": "田中[たなか]クリニックからのお知[し]らせ\n今月[こんげつ]から予約[よやく]の方法[ほうほう]が変[か]わりました。前[まえ]は電話[でんわ]だけでしたが、今[いま]はインターネットでも予約[よやく]できます。ただし、熱[ねつ]がある方[かた]や初[はじ]めて来[く]る方[かた]は、先[さき]にお電話[でんわ]でご相談[そうだん]ください。保険証[ほけんしょう]を忘[わす]れないようにお持[も]ちください。",
        "translationVi": "Thông báo từ phòng khám Tanaka:\nTừ tháng này cách đặt lịch đã thay đổi. Trước kia chỉ có điện thoại nhưng giờ có thể đặt qua internet. Tuy nhiên người bị sốt hoặc đến lần đầu vui lòng gọi điện trao đổi trước. Đừng quên mang theo thẻ bảo hiểm.",
        "keyVocab": ["予約", "方法", "相談", "保険証"],
        "questions": [
            {
                "questionJp": "今月から新しくできるようになったことは何ですか。",
                "questionVi": "Từ tháng này có thể làm gì mới?",
                "options": ["日曜日に来る", "インターネットで予約する", "無料で診てもらう", "カードを使わない"],
                "correctIndex": 1,
                "explanationVi": "Thông báo nêu: 「今はインターネットでも予約できます。」"
            },
            {
                "questionJp": "熱がある人はまず何をしますか。",
                "questionVi": "Người bị sốt cần làm gì trước?",
                "options": ["すぐ病院へ走る", "先に電話で相談する", "家で三日待つ", "メールだけ送る"],
                "correctIndex": 1,
                "explanationVi": "Câu sau lưu ý: 「熱がある方や初めて来る方は、先にお電話でご相談ください。」"
            }
        ]
    },
    {
        "id": "read_n4_10",
        "level": "N4",
        "titleJp": "ピアノの練習",
        "titleVi": "Luyện tập piano",
        "passageJp": "私は子供のころ、母に言われてピアノを習い始めました。最初は毎日練習するのが嫌で、よくやめたくなりました。でも、好きな映画の曲を自分で弾けるようになったとき、とてもうれしくなりました。今は趣味として楽しく続けています。",
        "passageFurigana": "私[わたし]は子供[こども]のころ、母[はは]に言[い]われてピアノを習[なら]い始[はじ]めました。最初[さいしょ]は毎日[まいにち]練習[れんしゅう]するのが嫌[いや]で、よくやめたくなりました。でも、好[す]きな映画[えいが]の曲[きょく]を自分[じぶん]で弾[ひ]けるようになったとき、とてもうれしくなりました。今[いま]は趣味[しゅみ]として楽[たの]しく続[つづ]けています。",
        "translationVi": "Hồi nhỏ tôi bắt đầu học piano theo lời mẹ bảo. Ban đầu ngày nào cũng phải tập nên tôi rất chán và muốn bỏ. Nhưng khi tự đánh được bản nhạc trong bộ phim yêu thích, tôi thấy vui lắm. Giờ tôi vẫn vui vẻ duy trì như một sở thích.",
        "keyVocab": ["習い始め", "練習", "弾ける", "趣味"],
        "questions": [
            {
                "questionJp": "どうしてピアノが嫌だったのが変わりましたか。",
                "questionVi": "Vì sao thái độ ghét piano lại thay đổi?",
                "options": ["先生が怖くなったから", "好きな映画の曲が弾けるようになったから", "友達がやめたから", "テストがなくなったから"],
                "correctIndex": 1,
                "explanationVi": "Khi tự đàn được bản nhạc phim yêu thích, người viết trở nên rất vui."
            },
            {
                "questionJp": "今はピアノについてどう思っていますか。",
                "questionVi": "Bây giờ người viết nghĩ gì về piano?",
                "options": ["もうやめたい", "仕事にしたい", "趣味として楽しく続けている", "あまり好きではない"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối ghi: 「今は趣味として楽しく続けています。」"
            }
        ]
    },

    # ==================== N3 (10) ====================
    {
        "id": "read_n3_01",
        "level": "N3",
        "titleJp": "リモートワークのメリットと課題",
        "titleVi": "Ưu điểm và thách thức của làm việc từ xa",
        "passageJp": "最近、自宅で仕事をするリモートワークが広まっている。通勤時間がなくなるため、家族と過ごす時間が増えたり、自分のペースで集中できたりする点は大きな利点だ。一方で、同僚とのちょっとした会話が減り、仕事の相談がしにくくなったと感じる人も少なくない。大切なのは、対面とオンラインの良さを状況に応じて使い分けることだろう。",
        "passageFurigana": "最近[さいきん]、自宅[じたく]で仕事[しごと]をするリモートワークが広[ひろ]まっている。通勤[つうきん]時間[じかん]がなくなるため、家族[かぞく]と過[す]ごす時間[じかん]が増[ふ]えたり、自分[じぶん]のペースで集中[しゅうちゅう]できたりする点[てん]は大[おお]きな利点[りてん]だ。一方[いっぽう]で、同僚[どうりょう]とのちょっとした会話[かいわ]が減[へ]り、仕事[しごと]の相談[そうだん]がしにくくなったと感[かん]じる人[ひと]も少[すく]なくない。大切[たいせつ]なのは、対面[たいめん]とオンラインの良[よ]さを状況[じょうきょう]に応[おう]じて使[つか]い分[わ]けることだろう。",
        "translationVi": "Gần đây làm việc từ xa tại nhà đang phổ biến. Nhờ tiết kiệm thời gian đi lại nên tăng thời gian cho gia đình và dễ tập trung theo nhịp riêng — đó là lợi ích lớn. Mặt khác, không ít người thấy các cuộc trò chuyện nhỏ với đồng nghiệp giảm đi, khó trao đổi công việc hơn. Điều quan trọng là kết hợp linh hoạt ưu điểm giữa trực tiếp và trực tuyến tùy tình huống.",
        "keyVocab": ["通勤", "利点", "同僚", "対面"],
        "questions": [
            {
                "questionJp": "リモートワークの利点として挙げられているのはどれか。",
                "questionVi": "Lợi điểm nào được nêu ra cho làm việc từ xa?",
                "options": ["給料が上がる", "通勤時間がなくなる", "会議が全部なくなる", "同僚とよく話せる"],
                "correctIndex": 1,
                "explanationVi": "Câu thứ hai nói rõ: 「通勤時間がなくなるため、家族と過ごす時間が増えたり…」"
            },
            {
                "questionJp": "筆者が困ると考えていることは何か。",
                "questionVi": "Vấn đề khó khăn được nhắc đến là gì?",
                "options": ["パソコンが壊れやすい", "電気代が安くなりすぎる", "同僚との会話や相談がしにくくなる", "家族と会えなくなる"],
                "correctIndex": 2,
                "explanationVi": "Mặt hạn chế nêu: 「同僚とのちょっとした会話が減り、仕事の相談がしにくくなった」."
            },
            {
                "questionJp": "筆者はこれからどうすればいいと言っているか。",
                "questionVi": "Tác giả khuyên nên làm thế nào?",
                "options": ["全部オフィスに戻すべきだ", "オンラインだけにすべきだ", "状況に応じて対面と使い分ける", "仕事を減らすべきだ"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối kết luận: 「対面とオンラインの良さを状況に応じて使い分けることだろう。」"
            }
        ]
    },
    {
        "id": "read_n3_02",
        "level": "N3",
        "titleJp": "電子書籍と紙の本",
        "titleVi": "Sách điện tử và sách giấy",
        "passageJp": "スマートフォンやタブレットで本を読む人が増えた。何百冊も持ち歩けるうえ、場所を取らないので、旅行や通勤にはとても便利だ。しかし、私はやはり紙の本が好きだ。ページをめくる音や紙のにおいを感じると、内容が頭に入りやすい気がする。また、読み終わった本を本棚に並べると、自分の思い出が増えていくような喜びがある。",
        "passageFurigana": "スマートフォンやタブレットで本[ほん]を読[よ]む人[ひと]が増[ふ]えた。何百冊[なんびゃくさつ]も持[も]ち歩[ある]けるうえ、場所[ばしょ]を取[と]らないので、旅行[りょこう]や通勤[つうきん]にはとても便利[べんり]だ。しかし、私[わたし]はやはり紙[かみ]の本[ほん]が好[す]きだ。ページをめくる音[おと]や紙[かみ]のにおいを感[かん]じると、内容[ないよう]が頭[あたま]に入[はい]りやすい気[き]がする。また、読[よ]み終[お]わった本[ほん]を本棚[ほんだな]に並[なら]べると、自分[じぶん]の思[おも]い出[で]が増[ふ]えていくような喜[よろこ]びがある。",
        "translationVi": "Số người đọc sách trên điện thoại và máy tính bảng ngày càng tăng. Mang theo được hàng trăm quyển lại không tốn chỗ nên rất tiện khi du lịch hay đi làm. Tuy vậy tôi vẫn thích sách giấy hơn. Cảm nhận tiếng lật trang và mùi giấy giúp nội dung dễ thấm vào đầu. Xếp sách đã đọc lên kệ cũng mang lại niềm vui như lưu giữ kỷ niệm.",
        "keyVocab": ["電子書籍", "めくる", "内容", "本棚"],
        "questions": [
            {
                "questionJp": "電子書籍の良い点は何か。",
                "questionVi": "Ưu điểm của sách điện tử là gì?",
                "options": ["紙のにおいがする", "本棚に並べられる", "たくさん持ち歩けて場所を取らない", "電池がいらない"],
                "correctIndex": 2,
                "explanationVi": "Bài nêu: 「何百冊も持ち歩けるうえ、場所を取らないので、旅行や通勤にはとても便利だ。」"
            },
            {
                "questionJp": "筆者が紙の本を好きな理由ではないものはどれか。",
                "questionVi": "Điều nào KHÔNG phải lý do tác giả thích sách giấy?",
                "options": ["ページをめくる音が好き", "内容が頭に入りやすい", "思い出として本棚に並べられる", "軽くて何百冊も持ち運べる"],
                "correctIndex": 3,
                "explanationVi": "Nhẹ và mang hàng trăm quyển là ưu điểm của sách điện tử, không phải sách giấy."
            },
            {
                "questionJp": "電子書籍が向いている場面として挙げられているのはどれか。",
                "questionVi": "Tình huống nào được nêu là tiện khi dùng sách điện tử?",
                "options": ["図書館で借りるとき", "旅行や通勤のとき", "友達に貸すとき", "本棚を飾るとき"],
                "correctIndex": 1,
                "explanationVi": "Câu hai nêu: 「旅行や通勤にはとても便利だ。」"
            }
        ]
    },
    {
        "id": "read_n3_03",
        "level": "N3",
        "titleJp": "食品ロスを減らすために",
        "titleVi": "Để giảm lãng phí thực phẩm",
        "passageJp": "日本では、まだ食べられるのに捨てられてしまう「食品ロス」が問題になっている。店だけでなく、家庭から出る量も意外に多い。冷蔵庫の奥にある食材を忘れたまま期限が切れてしまうことが原因だ。これを防ぐには、買い物に行く前に必ず冷蔵庫の中を確認し、必要な分だけ買う習慣をつけることが効果的である。",
        "passageFurigana": "日本[にほん]では、まだ食[た]べられるのに捨[す]てられてしまう「食品[しょくひん]ロス」が問題[もんだい]になっている。店[みせ]だけでなく、家庭[かてい]から出[で]る量[りょう]も意外[いがい]に多[おお]い。冷蔵庫[れいぞうこ]の奥[おく]にある食材[しょくざい]を忘[わす]れたまま期限[きげん]が切[き]れてしまうことが原因[げんいん]だ。これを防[ふせ]ぐには、買[か]い物[もの]に行[い]く前[まえ]に必[かなら]ず冷蔵庫[れいぞうこ]の中[なか]を確認[かくにん]し、必要[ひつよう]な分[ぶん]だけ買[か]う習慣[しゅうかん]をつけることが効果的[こうかてき]である。",
        "translationVi": "Ở Nhật, tình trạng 'lãng phí thực phẩm' — vứt bỏ đồ ăn vẫn còn ăn được — đang là vấn đề. Không chỉ từ cửa hàng mà lượng rác từ gia đình cũng nhiều bất ngờ. Nguyên nhân là do quên thực phẩm nằm sâu trong tủ lạnh để hết hạn. Để ngăn chặn, cách hiệu quả là luôn kiểm tra tủ lạnh trước khi đi chợ và chỉ mua đúng lượng cần thiết.",
        "keyVocab": ["食品ロス", "食材", "期限", "効果的"],
        "questions": [
            {
                "questionJp": "家庭で食品ロスが起きる主な原因は何か。",
                "questionVi": "Nguyên nhân chính gây lãng phí thực phẩm trong gia đình là gì?",
                "options": ["冷蔵庫が小さいから", "奥の食材を忘れて期限が切れるから", "店が安すぎるから", "料理が下手だから"],
                "correctIndex": 1,
                "explanationVi": "Bài nêu: 「冷蔵庫の奥にある食材を忘れたまま期限が切れてしまうことが原因だ。」"
            },
            {
                "questionJp": "筆者がすすめる対策はどれか。",
                "questionVi": "Biện pháp tác giả khuyên là gì?",
                "options": ["毎日外食する", "安いときにたくさん買う", "買い物前に冷蔵庫を確認する", "冷蔵庫を使わない"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối ghi rõ: 「買い物に行く前に必ず冷蔵庫の中を確認し、必要な分だけ買う」."
            },
            {
                "questionJp": "「食品ロス」とはどのような問題か。",
                "questionVi": "'Lãng phí thực phẩm' là vấn đề gì?",
                "options": ["食べ物が足りなくなること", "まだ食べられるのに捨てられてしまうこと", "食品の値段が上がること", "料理の味が悪くなること"],
                "correctIndex": 1,
                "explanationVi": "Câu đầu định nghĩa: 「まだ食べられるのに捨てられてしまう『食品ロス』」."
            }
        ]
    },
    {
        "id": "read_n3_04",
        "level": "N3",
        "titleJp": "引っ越しのご挨拶メール",
        "titleVi": "Email chào tạm biệt khi chuyển bộ phận",
        "passageJp": "営業部の皆様\nいつも大変お世話になっております。田中です。このたび、来月から大阪支社へ転勤することになりました。東京での三年間、皆様のおかげでたくさんのことを学び、成長できました。本当にお世話になりました。大阪に行っても、引き続きよろしくお願いいたします。",
        "passageFurigana": "営業部[えいぎょうぶ]の皆様[みなさま]\nいつも大変[たいへん]お世話[せわ]になっております。田中[たなか]です。このたび、来月[らいげつ]から大阪[おおさか]支社[ししゃ]へ転勤[てんきん]することになりました。東京[とうきょう]での三年間[さんねんかん]、皆様[みなさま]のおかげでたくさんのことを学[まな]び、成長[せいちょう]できました。本当[ほんとう]にお世話[せわ]になりました。大阪[おおさか]に行[い]っても、引[ひ]き続[つづ]きよろしくお願[ねが]いいたします。",
        "translationVi": "Kính gửi anh chị phòng Kinh doanh,\nTôi là Tanaka. Từ tháng sau tôi sẽ chuyển công tác về chi nhánh Osaka. Trong ba năm ở Tokyo, nhờ mọi người giúp đỡ tôi đã học được nhiều điều và trưởng thành hơn. Thực sự cảm ơn anh chị rất nhiều. Sang Osaka rồi vẫn mong nhận được sự hỗ trợ của mọi người.",
        "keyVocab": ["営業部", "支社", "転勤", "成長"],
        "questions": [
            {
                "questionJp": "田中さんは来月からどうなりますか。",
                "questionVi": "Từ tháng sau Tanaka sẽ ra sao?",
                "options": ["会社を辞める", "大阪支社へ転勤する", "営業部の部長になる", "海外へ留学する"],
                "correctIndex": 1,
                "explanationVi": "Email ghi: 「来月から大阪支社へ転勤することになりました。」"
            },
            {
                "questionJp": "田中さんが東京で働いた期間はどれくらいですか。",
                "questionVi": "Tanaka đã làm việc ở Tokyo bao lâu?",
                "options": ["一年間", "二年間", "三年間", "五年間"],
                "correctIndex": 2,
                "explanationVi": "Bài nêu: 「東京での三年間、皆様のおかげで…」"
            }
        ]
    },
    {
        "id": "read_n3_05",
        "level": "N3",
        "titleJp": "朝型生活に変えてみて",
        "titleVi": "Thử đổi sang lối sống dậy sớm",
        "passageJp": "以前は夜遅くまで起きていて、朝はいつもぎりぎりに起きていた。しかし、先月から思い切って夜十一時に寝て朝六時に起きる生活に変えてみた。朝の静かな時間に読書や英語の勉強ができるので、一日がとても長く感じられる。気持ちにも余裕が生まれ、遅刻の心配もなくなった。",
        "passageFurigana": "以前[いぜん]は夜遅[よるおそ]くまで起[お]きていて、朝[あさ]はいつもぎりぎりに起[お]きていた。しかし、先月[せんげつ]から思[おも]い切[き]って夜[よる]十一時[じゅういちじ]に寝[ね]て朝[あさ]六時[ろくじ]に起[お]きる生活[せいかつ]に変[か]えてみた。朝[あさ]の静[しず]かな時間[じかん]に読書[どくしょ]や英語[えいご]の勉強[べんきょう]ができるので、一日[いちにち]がとても長[なが]く感[かん]じられる。気持[きも]ちにも余裕[よゆう]が生[う]まれ、遅刻[ちこく]の心配[しんぱい]もなくなった。",
        "translationVi": "Trước đây tôi hay thức khuya và sáng luôn dậy sát giờ. Tuy nhiên từ tháng trước tôi mạnh dạn đổi sang ngủ lúc 11 giờ đêm và dậy lúc 6 giờ sáng. Buổi sáng yên tĩnh có thể đọc sách và học tiếng Anh nên cảm giác một ngày rất dài. Tinh thần cũng thoải mái hơn và chẳng còn lo đi trễ.",
        "keyVocab": ["思い切って", "読書", "余裕", "遅刻"],
        "questions": [
            {
                "questionJp": "筆者は朝の時間に何をしていますか。",
                "questionVi": "Buổi sáng tác giả làm gì?",
                "options": ["テレビを見ている", "読書や英語の勉強", "長い昼寝", "買い物"],
                "correctIndex": 1,
                "explanationVi": "Câu ba ghi: 「朝の静かな時間に読書や英語の勉強ができるので」."
            },
            {
                "questionJp": "生活を変えてどんな良いことがあったか。",
                "questionVi": "Đổi lối sống mang lại điều tốt gì?",
                "options": ["残業が増えた", "気持ちに余裕が生まれ遅刻の心配がなくなった", "寝不足になった", "朝ご飯を食べなくなった"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối nêu rõ hai kết quả tích cực: tinh thần thoải mái và hết lo trễ giờ."
            }
        ]
    },
    {
        "id": "read_n3_06",
        "level": "N3",
        "titleJp": "ボランティア活動の経験",
        "titleVi": "Trải nghiệm hoạt động tình nguyện",
        "passageJp": "先月、地域の海岸を掃除するボランティアに参加した。最初は自分の時間を削ることに少し迷いがあったが、実際に参加してみると、高校生から高齢者まで幅広い年代の人と協力できて楽しかった。きれいになった砂浜を見て、誰かの役に立てた実感がわいた。また次の機会も参加したい。",
        "passageFurigana": "先月[せんげつ]、地域[ちいき]の海岸[かいがん]を掃除[そうじ]するボランティアに参加[さんか]した。最初[さいしょ]は自分[じぶん]の時間[じかん]を削[けず]ることに少[すこ]し迷[まよ]いがあったが、実際[じっさい]に参加[さんか]してみると、高校生[こうこうせい]から高齢者[こうれいしゃ]まで幅広[はばひろ]い年代[ねんだい]の人[ひと]と協力[きょうりょく]できて楽[たの]しかった。きれいになった砂浜[すなはま]を見[み]て、誰[だれ]かの役[やく]に立[た]てた実感[じっかん]がわいた。また次[つぎ]の機会[きかい]も参加[さんか]したい。",
        "translationVi": "Tháng trước tôi tham gia tình nguyện dọn sạch bờ biển địa phương. Ban đầu tôi hơi phân vân vì mất thời gian riêng, nhưng thực tế tham gia thì được hợp tác với đủ mọi lứa tuổi từ học sinh đến người lớn tuổi rất vui. Nhìn bãi cát sạch bóng, tôi cảm nhận rõ mình đã giúp ích cho cộng đồng. Lần tới tôi lại muốn tham gia nữa.",
        "keyVocab": ["海岸", "迷い", "高齢者", "砂浜"],
        "questions": [
            {
                "questionJp": "筆者は参加する前にどう思っていましたか。",
                "questionVi": "Trước khi tham gia tác giả nghĩ gì?",
                "options": ["絶対に楽しいと思っていた", "時間を削ることに少し迷いがあった", "海に行きたかっただけ", "お金がもらえると思った"],
                "correctIndex": 1,
                "explanationVi": "Câu hai ghi: 「最初は自分の時間を削ることに少し迷いがあったが」."
            },
            {
                "questionJp": "参加してみてどう感じましたか。",
                "questionVi": "Sau khi tham gia cảm thấy thế nào?",
                "options": ["もう参加したくない", "疲れただけだった", "人の役に立てた実感があり次回も参加したい", "若い人しかいなかった"],
                "correctIndex": 2,
                "explanationVi": "Hai câu cuối thể hiện cảm giác có ích và mong muốn tiếp tục tham gia."
            }
        ]
    },
    {
        "id": "read_n3_07",
        "level": "N3",
        "titleJp": "キャッシュレス決済の広がり",
        "titleVi": "Sự lan rộng của thanh toán không tiền mặt",
        "passageJp": "財布に現金を入れずに、スマートフォンだけで買い物を済ませる人が増えている。小銭を探す手間がなく、支払い履歴が自動で残るため、家計の管理がしやすくなるのが魅力だ。ただし、災害などで停電したときには使えない恐れがある。万が一に備えて、少しは現金も持ち歩いておくべきだろう。",
        "passageFurigana": "財布[さいふ]に現金[げんきん]を入[い]れずに、スマートフォンだけで買[か]い物[もの]を済[す]ませる人[ひと]が増[ふ]えている。小銭[こぜに]を探[さが]す手間[てま]がなく、支払[しはら]い履歴[りれき]が自動[じどう]で残[のこ]るため、家計[かけい]の管理[かんり]がしやすくなるのが魅力[みりょく]だ。ただし、災害[さいがい]などで停電[ていでん]したときには使[つか]えない恐[おそ]れがある。万が一[まんがいち]に備[そな]えて、少[すこ]しは現金[げんきん]も持[も]ち歩[ある]いておくべきだろう。",
        "translationVi": "Ngày càng nhiều người đi mua sắm chỉ bằng điện thoại mà không để tiền mặt trong ví. Điểm hấp dẫn là không mất công tìm tiền lẻ và lịch sử thanh toán tự động lưu giúp dễ quản lý chi tiêu. Tuy nhiên khi mất điện do thiên tai có nguy cơ không dùng được. Đề phòng bất trắc vẫn nên mang theo một ít tiền mặt.",
        "keyVocab": ["現金", "履歴", "停電", "万が一"],
        "questions": [
            {
                "questionJp": "スマホ決済のどんなところが家計管理に便利か。",
                "questionVi": "Điểm nào tiện cho việc quản lý chi tiêu gia đình?",
                "options": ["ポイントが二倍になる", "支払い履歴が自動で残る", "停電のときも使える", "小銭が増える"],
                "correctIndex": 1,
                "explanationVi": "Bài nêu: 「支払い履歴が自動で残るため、家計の管理がしやすくなる」."
            },
            {
                "questionJp": "筆者は現金についてどう言っているか。",
                "questionVi": "Tác giả khuyên gì về tiền mặt?",
                "options": ["全く持たなくていい", "全部銀行に入れる", "停電に備えて少しは持ち歩くべき", "買い物には使わない"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối ghi: 「万が一に備えて、少しは現金も持ち歩いておくべきだろう。」"
            }
        ]
    },
    {
        "id": "read_n3_08",
        "level": "N3",
        "titleJp": "言葉づかいと人間関係",
        "titleVi": "Cách dùng từ và quan hệ con người",
        "passageJp": "親しい間柄でも、「ありがとう」や「ごめんね」といった基本の言葉を口にすることは大切だ。言わなくても分かってくれるだろうと思っていると、いつの間にかすれ違いが生まれてしまう。照れくさいかもしれないが、感謝の気持ちは言葉にして伝えるからこそ、相手との信頼が深まっていくのである。",
        "passageFurigana": "親[した]しい間柄[あいだがら]でも、「ありがとう」や「ごめんね」といった基本[きほん]の言葉[ことば]を口[くち]にすることは大切[たいせつ]だ。言[い]わなくても分[わ]かってくれるだろうと思[おも]っていると、いつの間[ま]にかすれ違[ちが]いが生[う]まれてしまう。照[て]れくさいかもしれないが、感謝[かんしゃ]の気持[きも]ちは言葉[ことば]にして伝[つた]えるからこそ、相手[あいて]との信頼[しんらい]が深[ふか]まっていくのである。",
        "translationVi": "Dù thân thiết đến đâu thì việc nói ra những lời cơ bản như 'cảm ơn' hay 'xin lỗi' cũng rất quan trọng. Cứ nghĩ không nói người ta cũng tự hiểu thì sẽ vô tình nảy sinh hiểu lầm. Có thể hơi ngượng nhưng chính nhờ nói thành lời lòng biết ơn mà niềm tin với đối phương mới ngày càng sâu sắc.",
        "keyVocab": ["間柄", "すれ違い", "感謝", "信頼"],
        "questions": [
            {
                "questionJp": "「言わなくても分かるだろう」と思っているとどうなるか。",
                "questionVi": "Nếu cứ nghĩ 'không nói cũng hiểu' thì sao?",
                "options": ["もっと仲良くなる", "すれ違いが生まれる", "照れくさくなくなる", "話さなくて済む"],
                "correctIndex": 1,
                "explanationVi": "Câu hai chỉ ra: 「いつの間にかすれ違いが生まれてしまう。」"
            },
            {
                "questionJp": "筆者が一番伝えたいことは何か。",
                "questionVi": "Thông điệp chính của tác giả là gì?",
                "options": ["親しい人には敬語を使う", "感謝や謝罪は言葉にして伝えるべき", "友達は少ない方がいい", "メールだけで連絡する"],
                "correctIndex": 1,
                "explanationVi": "Toàn bài nhấn mạnh việc nói rõ lời cảm ơn/xin lỗi để xây dựng niềm tin."
            }
        ]
    },
    {
        "id": "read_n3_09",
        "level": "N3",
        "titleJp": "市民プール改修のお知らせ",
        "titleVi": "Thông báo sửa chữa hồ bơi thành phố",
        "passageJp": "ご利用の皆様へ\n安全点検および設備の改修工事のため、来月一日から二十日まで市民プールを休館いたします。工事期間中はトレーニング室もご利用になれません。なお、定期券をお持ちの方は、休館日数分の期限を自動的に延長いたします。ご不便をおかけしますが、ご理解のほどお願い申し上げます。",
        "passageFurigana": "ご利用[りよう]の皆様[みなさま]へ\n安全[あんぜん]点検[てんけん]および設備[せつび]の改修[かいしゅう]工事[こうじ]のため、来月[らいげつ]一日[ついたち]から二十日[はつか]まで市民[しみん]プールを休館[きゅうかん]いたします。工事[こうじ]期間中[きかんちゅう]はトレーニング室[しつ]もご利用[りよう]になれません。なお、定期券[ていきけん]をお持[も]ちの方[かた]は、休館[きゅうかん]日数分[にっすうぶん]の期限[きげん]を自動的[じどうてき]に延長[えんちょう]いたします。ご不便[ふべん]をおかけしますが、ご理解[りかい]のほどお願[ねが]い申[もう]し上[あ]げます。",
        "translationVi": "Kính gửi quý khách,\nDo kiểm tra an toàn và sửa chữa thiết bị, hồ bơi thành phố sẽ tạm đóng cửa từ ngày 1 đến ngày 20 tháng sau. Trong thời gian thi công, phòng tập cũng ngừng hoạt động. Khách có vé định kỳ sẽ được tự động gia hạn thêm đúng số ngày đóng cửa. Mong quý khách thông cảm vì sự bất tiện.",
        "keyVocab": ["改修", "休館", "定期券", "延長"],
        "questions": [
            {
                "questionJp": "市民プールが休みになる理由は何か。",
                "questionVi": "Lý do hồ bơi tạm nghỉ là gì?",
                "options": ["大会が開かれるから", "点検と改修工事のため", "スタッフが少ないから", "季節が変わるから"],
                "correctIndex": 1,
                "explanationVi": "Thông báo nêu rõ: 「安全点検および設備の改修工事のため」."
            },
            {
                "questionJp": "定期券を持っている人はどうする必要があるか。",
                "questionVi": "Người có vé định kỳ cần làm gì?",
                "options": ["窓口で手続きする", "新しく買い直す", "何もしなくてよい（自動延長）", "お金を払い戻す"],
                "correctIndex": 2,
                "explanationVi": "Thông báo cho biết hạn dùng được tự động gia hạn (自動的に延長いたします)."
            }
        ]
    },
    {
        "id": "read_n3_10",
        "level": "N3",
        "titleJp": "失敗から学ぶこと",
        "titleVi": "Bài học từ thất bại",
        "passageJp": "誰でも失敗するのは怖いものだ。私も仕事で大きなミスをしたときは、しばらく落ち込んで何も手につかなかった。しかし、上司に「失敗を隠すことが一番まずい。原因を見つけて次に生かせばいい」と言われて気が楽になった。今では、挑戦して失敗する経験は、何もしないことよりずっと価値があると思っている。",
        "passageFurigana": "誰[だれ]でも失敗[しっぱい]するのは怖[こわ]いものだ。私[わたし]も仕事[しごと]で大[おお]きなミスをしたときは、しばらく落[お]ち込[こ]んで何[なに]も手[て]につかなかった。しかし、上司[じょうし]に「失敗[しっぱい]を隠[かく]すことが一番[いちばん]まずい。原因[げんいん]を見[み]つけて次[つぎ]に生[い]かせばいい」と言[い]われて気[き]が楽[らく]になった。今[いま]では、挑戦[ちょうせん]して失敗[しっぱい]する経験[けいけん]は、何[なに]もしないことよりずっと価値[かち]があると思[おも]っている。",
        "translationVi": "Ai cũng sợ thất bại cả. Bản thân tôi khi phạm sai lầm lớn trong công việc cũng từng suy sụp đến chẳng làm được gì. Nhưng sếp bảo: 'Giấu lỗi mới là tệ nhất. Tìm nguyên nhân rồi rút kinh nghiệm cho lần sau là được.' Nghe vậy tôi nhẹ lòng hẳn. Giờ tôi nghĩ trải nghiệm dám thử dù thất bại vẫn đáng giá hơn không làm gì.",
        "keyVocab": ["落ち込んで", "隠す", "原因", "価値"],
        "questions": [
            {
                "questionJp": "上司は一番いけないことは何だと言ったか。",
                "questionVi": "Sếp nói điều tệ nhất là gì?",
                "options": ["挑戦すること", "失敗を隠すこと", "早く帰ること", "人に相談すること"],
                "correctIndex": 1,
                "explanationVi": "Lời sếp ghi rõ: 「失敗を隠すことが一番まずい。」"
            },
            {
                "questionJp": "筆者は今、失敗についてどう考えているか。",
                "questionVi": "Giờ tác giả nghĩ gì về thất bại?",
                "options": ["二度としたくない", "何もしないより価値がある", "絶対に許されない", "運が悪かっただけ"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối nêu: 「挑戦して失敗する経験は、何もしないことよりずっと価値があると思っている。」"
            }
        ]
    },

    # ==================== N2 (10) ====================
    {
        "id": "read_n2_01",
        "level": "N2",
        "titleJp": "効率化の落とし穴",
        "titleVi": "Cái bẫy của tối ưu hóa hiệu suất",
        "passageJp": "現代社会では、あらゆる分野で「効率化」や「時短」がもてはやされている。確かに、無駄な作業を減らし生産性を高めることは歓迎すべき傾向である。しかしながら、何でも効率だけで測ろうとすると、人の心を育てる「余白」まで失われかねない。例えば、目的地へ最短距離で行くだけでなく、時には遠回りをして初めて気づく景色があるように、創造性や豊かな発想は、一見非効率に見える試行錯誤の中から生まれることも多いのだ。",
        "passageFurigana": "現代社会[げんだいしゃかい]では、あらゆる分野[ぶんや]で「効率化[こうりつか]」や「時短[じたん]」がもてはやされている。確[たし]かに、無駄[むだ]な作業[さぎょう]を減[へ]らし生産性[せいさんせい]を高[たか]めることは歓迎[かんげい]すべき傾向[けいこう]である。しかしながら、何[なん]でも効率[こうりつ]だけで測[はか]ろうとすると、人[ひと]の心[こころ]を育[そだ]てる「余白[よはく]」まで失[うしな]われかねない。例[たと]えば、目的地[もくてきち]へ最短距離[さいたんきょり]で行[い]くだけでなく、時[とき]には遠回[とおまわ]りをして初[はじ]めて気[き]づく景色[けしき]があるように、創造性[そうぞうせい]や豊[ゆた]かな発想[はっそう]は、一見[いっけん]非効率[ひこうりつ]に見[み]える試行錯誤[しこうさくご]の中[なか]から生[う]まれることも多[おお]いのだ。",
        "translationVi": "Trong xã hội hiện đại, 'tối ưu hiệu suất' và 'tiết kiệm thời gian' được đề cao ở mọi lĩnh vực. Quả thật việc cắt giảm thao tác thừa để tăng năng suất là đáng hoan nghênh. Tuy nhiên nếu đo lường mọi thứ chỉ bằng hiệu suất thì ta có nguy cơ đánh mất 'khoảng trống' nuôi dưỡng tâm hồn. Cũng như đôi lúc đi đường vòng mới thấy cảnh đẹp, tính sáng tạo và ý tưởng phong phú thường nảy sinh từ những lần thử sai tưởng chừng kém hiệu quả.",
        "keyVocab": ["効率化", "生産性", "余白", "試行錯誤"],
        "questions": [
            {
                "questionJp": "筆者が「効率化」に対して懸念していることは何か。",
                "questionVi": "Điều tác giả lo ngại về 'tối ưu hóa' là gì?",
                "options": ["費用が増えすぎること", "人の心を育てる余白や創造性が失われること", "作業時間が増えること", "技術が遅れること"],
                "correctIndex": 1,
                "explanationVi": "Tác giả cảnh báo việc chạy theo hiệu suất có thể làm mất khoảng trống tâm hồn (余白) và sự sáng tạo."
            },
            {
                "questionJp": "「遠回り」の例を通して筆者が言いたいことはどれか。",
                "questionVi": "Qua ví dụ 'đi đường vòng', tác giả muốn nhấn mạnh điều gì?",
                "options": ["最短距離を選ぶべきではない", "一見無駄に見える経験から創造性が生まれる", "旅行には地図が必要だ", "効率化は全く無意味だ"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối giải thích rõ: 「創造性や豊かな発想は、一見非効率に見える試行錯誤の中から生まれることも多い」."
            },
            {
                "questionJp": "文章全体の主旨に最も近いものはどれか。",
                "questionVi": "Ý chính sát nhất của toàn bài là gì?",
                "options": ["生産性は低下してもよい", "効率化を認めつつも余白の価値を見直すべき", "時短サービスは廃止すべきだ", "現代社会は非効率すぎる"],
                "correctIndex": 1,
                "explanationVi": "Tác giả ghi nhận lợi ích của hiệu suất nhưng khuyên giữ lại giá trị của khoảng trống và sự thử sai."
            }
        ]
    },
    {
        "id": "read_n2_02",
        "level": "N2",
        "titleJp": "地方移住の現実",
        "titleVi": "Thực tế chuyển về vùng quê sinh sống",
        "passageJp": "都会の喧騒や高い生活費を離れ、地方への移住を希望する若者が増加傾向にある。自然豊かな環境や広い住まい、地域住民との温かなつながりは確かに魅力的だ。もっとも、理想だけで飛び込むと後悔しかねない。公共交通機関の本数が限られている地域では車が不可欠となり、医療施設や働く場所の選択肢も都市部に比べて少ないのが現実である。事前の短期滞在などを通じて、暮らしの利便性と妥協点を冷静に見極めることが欠かせない。",
        "passageFurigana": "都会[とかい]の喧騒[けんそう]や高[たか]い生活費[せいかつひ]を離[はな]れ、地方[ちほう]への移住[いじゅう]を希望[きぼう]する若者[わかもの]が増加傾向[ぞうかけいこう]にある。自然[しぜん]豊[ゆた]かな環境[かんきょう]や広[ひろ]い住[す]まい、地域住民[ちいきじゅうみん]との温[あたた]かなつながりは確[たし]かに魅力的[みりょくてき]だ。もっとも、理想[りそう]だけで飛[と]び込[こ]むと後悔[こうかい]しかねない。公共交通機関[こうきょうこうつうきかん]の本数[ほんすう]が限[かぎ]られている地域[ちいき]では車[くるま]が不可欠[ふかけつ]となり、医療施設[いりょうしせつ]や働[はたら]く場所[ばしょ]の選択肢[せんたくし]も都市部[としぶ]に比[くら]べて少[すく]ないのが現実[げんじつ]である。事前[じぜん]の短期滞在[たんきたいざい]などを通[つう]じて、暮[く]らしの利便性[りべんせい]と妥協点[だきょうてん]を冷静[れいせい]に見極[みきわ]めることが欠[か]かせない。",
        "translationVi": "Ngày càng nhiều bạn trẻ muốn rời sự ồn ào và chi phí đắt đỏ nơi đô thị để về quê sống. Môi trường thiên nhiên, nhà rộng và sự gắn kết cộng đồng quả rất hấp dẫn. Tuy vậy chỉ lao vào bằng lý tưởng dễ dẫn đến hối tiếc. Giao thông công cộng ít chuyến nên ô tô gần như bắt buộc, bệnh viện và cơ hội việc làm cũng hạn chế hơn thành phố. Cần ở thử ngắn hạn trước để đánh giá thực tế mức độ tiện lợi và điểm chấp nhận được.",
        "keyVocab": ["移住", "不可欠", "選択肢", "見極める"],
        "questions": [
            {
                "questionJp": "地方生活の課題として述べられていないものはどれか。",
                "questionVi": "Điều nào KHÔNG được nêu là khó khăn khi sống ở địa phương?",
                "options": ["車が不可欠になること", "医療施設が少ないこと", "働く場所の選択肢が少ないこと", "自然環境が悪いこと"],
                "correctIndex": 3,
                "explanationVi": "Thiên nhiên ở địa phương được đánh giá là phong phú và hấp dẫn (自然豊かな環境)."
            },
            {
                "questionJp": "後悔しないために筆者が勧めていることは何か。",
                "questionVi": "Để không hối hận, tác giả khuyên gì?",
                "options": ["すぐ家を購入する", "事前の短期滞在で現実を見極める", "車を持たずに移住する", "住民との交流を避ける"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối ghi: 「事前の短期滞在などを通じて…冷静に見極めることが欠かせない。」"
            }
        ]
    },
    {
        "id": "read_n2_03",
        "level": "N2",
        "titleJp": "AI時代の読解力",
        "titleVi": "Năng lực đọc hiểu thời AI",
        "passageJp": "生成AIの普及により、膨大な文章を一瞬で要約してもらうことが可能になった。忙しいビジネスパーソンにとって大きな武器であることは間違いない。しかし、要約だけを読んで理解したつもりになると、筆者が込めた微妙なニュアンスや論理の飛躍を見落としがちになる。AIが提示する情報を鵜呑みにせず、一次資料に当たって自分の頭で吟味する姿勢こそ、これからの時代に求められる真の読解力である。",
        "passageFurigana": "生成[せいせい]AIの普及[ふきゅう]により、膨大[ぼうだい]な文章[ぶんしょう]を一瞬[いっしゅん]で要約[ようやく]してもらうことが可能[かのう]になった。忙[いそが]しいビジネスパーソンにとって大[おお]きな武器[ぶき]であることは間違[まちが]いない。しかし、要約[ようやく]だけを読[よ]んで理解[りかい]したつもりになると、筆者[ひっしゃ]が込[こ]めた微妙[びみょう]なニュアンスや論理[ろんり]の飛躍[ひやく]を見落[みお]としがちになる。AIが提示[ていじ]する情報[じょうほう]を鵜呑[うの]みにせず、一次資料[いちじしりょう]に当[あ]たって自分[じぶん]の頭[あたま]で吟味[ぎんみ]する姿勢[しせい]こそ、これからの時代[じだい]に求[もと]められる真[しん]の読解力[どっかいりょく]である。",
        "translationVi": "Nhờ sự phổ biến của AI tạo sinh, việc tóm tắt lượng văn bản khổng lồ trong tích tắc đã trở nên khả thi. Đây chắc chắn là vũ khí lợi hại cho người bận rộn. Nhưng chỉ đọc tóm tắt rồi ngỡ đã hiểu sẽ dễ bỏ sót sắc thái tinh tế hoặc bước nhảy logic của tác giả. Không tin mù quáng thông tin AI đưa ra mà đối chiếu tài liệu gốc và tự mình thẩm định mới là năng lực đọc hiểu thực thụ của thời đại mới.",
        "keyVocab": ["膨大", "要約", "鵜呑み", "吟味"],
        "questions": [
            {
                "questionJp": "要約だけに頼る危険性は何か。",
                "questionVi": "Nguy cơ khi chỉ dựa vào bản tóm tắt là gì?",
                "options": ["読む速度が遅くなる", "ニュアンスや論理の飛躍を見落とす", "パソコンの容量が減る", "文章が長くなる"],
                "correctIndex": 1,
                "explanationVi": "Bài chỉ ra rõ: 「微妙なニュアンスや論理の飛躍を見落としがちになる。」"
            },
            {
                "questionJp": "「真の読解力」とはどのような姿勢か。",
                "questionVi": "'Năng lực đọc hiểu thực thụ' là thái độ thế nào?",
                "options": ["AIの答えをそのまま信じる", "要約を暗記する", "一次資料を確認し自分で吟味する", "長い文章を読まない"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối khẳng định việc kiểm chứng tài liệu gốc và tự đánh giá."
            },
            {
                "questionJp": "生成AIがビジネスパーソンにとって「大きな武器」とされる理由は何か。",
                "questionVi": "Vì sao AI tạo sinh là 'vũ khí lớn' cho người đi làm?",
                "options": ["膨大な文章を一瞬で要約できるから", "会議に出席してくれるから", "資料を自動で印刷するから", "感情を完全に理解するから"],
                "correctIndex": 0,
                "explanationVi": "Câu đầu nêu khả năng tóm tắt khối lượng văn bản khổng lồ trong tích tắc."
            }
        ]
    },
    {
        "id": "read_n2_04",
        "level": "N2",
        "titleJp": "社内研修の通知",
        "titleVi": "Thông báo khóa đào tạo nội bộ",
        "passageJp": "各位\n来月の業務改善研修についてご案内いたします。本研修は、若手社員を対象に、データ分析の基礎および問題解決の手法を学ぶことを目的としています。参加希望者は、今月二十日までに所属長を通じて人事部へお申し込みください。なお、定員は三十名とし、応募多数の場合は業務上の必要性を考慮したうえで選考を行いますので、あらかじめご了承ください。",
        "passageFurigana": "各位[かくい]\n来月[らいげつ]の業務[ぎょうむ]改善[かいぜん]研修[けんしゅう]についてご案内[あんない]いたします。本研修[ほんけんしゅう]は、若手社員[わかてしゃいん]を対象[たいしょう]に、データ分析[ぶんせき]の基礎[きそ]および問題解決[もんだいかいけつ]の手法[しゅほう]を学[まな]ぶことを目的[もくてき]としています。参加希望者[さんかきぼうしゃ]は、今月[こんげつ]二十日[はつか]までに所属長[しょぞくちょう]を通[つう]じて人事部[じんじぶ]へお申[もう]し込[こ]みください。なお、定員[ていいん]は三十名[さんじゅうめい]とし、応募多数[おうぼたすう]の場合[ばあい]は業務上[ぎょうむじょう]の必要性[ひつようせい]を考慮[こうりょ]したうえで選考[せんこう]を行[おこな]いますので、あらかじめご了承[りょうしょう]ください。",
        "translationVi": "Kính gửi anh chị,\nXin thông báo về khóa đào tạo cải tiến nghiệp vụ tháng sau dành cho nhân viên trẻ, mục tiêu học phân tích dữ liệu cơ bản và phương pháp giải quyết vấn đề. Người muốn tham gia đăng ký tới phòng Nhân sự thông qua trưởng bộ phận trước ngày 20 tháng này. Số lượng giới hạn 30 người; nếu vượt chỉ tiêu sẽ xét duyệt theo mức độ cần thiết công việc.",
        "keyVocab": ["研修", "所属長", "定員", "選考"],
        "questions": [
            {
                "questionJp": "参加申し込みはどのように行うか。",
                "questionVi": "Đăng ký tham gia bằng cách nào?",
                "options": ["当日会場で直接払う", "所属長を通じて人事部へ申し込む", "社長にメールする", "先着順でサイトから登録する"],
                "correctIndex": 1,
                "explanationVi": "Thông báo nêu: 「所属長を通じて人事部へお申し込みください。」"
            },
            {
                "questionJp": "応募が三十名を超えた場合どうなるか。",
                "questionVi": "Nếu số người đăng ký vượt quá 30 thì sao?",
                "options": ["全員参加できる", "研修を中止する", "業務上の必要性を考慮して選考する", "抽選で決める"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối ghi rõ: 「業務上の必要性を考慮したうえで選考を行います」."
            }
        ]
    },
    {
        "id": "read_n2_05",
        "level": "N2",
        "titleJp": "睡眠と記憶の関係",
        "titleVi": "Mối quan hệ giữa giấc ngủ và trí nhớ",
        "passageJp": "試験前になると徹夜をして勉強する学生が少なくないが、脳科学の観点からすると、これは決して効率的とは言えない。人が学んだ知識は、睡眠中に脳の中で整理され、長期記憶として定着していくからだ。睡眠不足の状態では集中力も判断力も大きく低下するため、せっかく覚えた内容も本番で引き出せなくなる。短時間でも良いので、質の高い睡眠を確保したうえで学習に取り組むことが、結果的に最も近道なのである。",
        "passageFurigana": "試験前[しけんまえ]になると徹夜[てつや]をして勉強[べんきょう]する学生[がくせい]が少[すく]なくないが、脳科学[のうかがく]の観点[かんてん]からすると、これは決[けっ]して効率的[こうりつてき]とは言[い]えない。人[ひと]が学[まな]んだ知識[ちしき]は、睡眠中[すいみんちゅう]に脳[のう]の中[なか]で整理[せいり]され、長期記憶[ちょうききおく]として定着[ていちゃく]していくからだ。睡眠不足[すいみんぶそく]の状態[じょうたい]では集中力[しゅうちゅうりょく]も判断力[はんだんりょく]も大[おお]きく低下[ていか]するため、せっかく覚[おぼ]えた内容[ないよう]も本番[ほんばん]で引[ひ]き出[だ]せなくなる。短時間[たんじかん]でも良[よ]いので、質[しつ]の高[たか]い睡眠[すいみん]を確保[かくほ]したうえで学習[がくしゅう]に取[と]り組[く]むことが、結果的[けっかてき]に最[もっと]も近道[ちかみち]なのである。",
        "translationVi": "Trước kỳ thi không ít học sinh thức trắng đêm ôn bài, nhưng xét từ góc độ khoa học não bộ thì cách này hoàn toàn không hiệu quả. Kiến thức đã học được não sắp xếp và củng cố thành trí nhớ dài hạn trong lúc ngủ. Thiếu ngủ khiến khả năng tập trung và phán đoán sụt giảm mạnh, khiến ta khó nhớ lại lúc thi thật. Đảm bảo giấc ngủ chất lượng mới là con đường ngắn nhất để đạt kết quả tốt.",
        "keyVocab": ["徹夜", "観点", "定着", "確保"],
        "questions": [
            {
                "questionJp": "筆者が徹夜勉強を勧めない最大の理由は何か。",
                "questionVi": "Lý do lớn nhất tác giả không khuyên thức trắng đêm học?",
                "options": ["電気代がかかるから", "睡眠中に記憶が整理・定着し不足すると集中力が落ちるから", "教科書が読めなくなるから", "友達と話せないから"],
                "correctIndex": 1,
                "explanationVi": "Cơ chế trí nhớ dài hạn cần giấc ngủ để sắp xếp và củng cố."
            },
            {
                "questionJp": "学習成果を上げるための近道はどれか。",
                "questionVi": "Con đường ngắn nhất để nâng cao kết quả học tập?",
                "options": ["カフェインをたくさん飲む", "質の高い睡眠を確保して学ぶ", "試験当日だけ勉強する", "毎日一時間だけ寝る"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối kết luận: 「質の高い睡眠を確保したうえで学習に取り組むことが…最も近道」."
            }
        ]
    },
    {
        "id": "read_n2_06",
        "level": "N2",
        "titleJp": "多文化共生とは",
        "titleVi": "Chung sống đa văn hóa là gì",
        "passageJp": "外国人住民の増加に伴い、「多文化共生」という言葉をよく耳にするようになった。しかし、互いの料理を紹介し合ったり、祭りを楽しんだりするだけでは十分とは言えない。本当に重要なのは、言語や価値観の違いから生じる摩擦を避けようとするのではなく、対話を通じて双方が歩み寄る姿勢だ。違いを認め合うことは簡単ではないが、その過程で社会全体がより柔軟で豊かなものへと変わっていくはずである。",
        "passageFurigana": "外国人住民[がいこくじんじゅうみん]の増加[ぞうか]に伴[ともな]い、「多文化[たぶんか]共生[きょうせい]」という言葉[ことば]をよく耳[みみ]にするようになった。しかし、互[たが]いの料理[りょうり]を紹介[しょうかい]し合[あ]ったり、祭[まつ]りを楽[たの]しんだりするだけでは十分[じゅうぶん]とは言[い]えない。本当[ほんとう]に重要[じゅうよう]なのは、言語[げんご]や価値観[かちかん]の違[ちが]いから生[しょう]じる摩擦[まさつ]を避[さ]けようとするのではなく、対話[たいわ]を通[つう]じて双方[そうほう]が歩[あゆ]み寄[よ]る姿勢[しせい]だ。違[ちが]いを認[みと]め合[あ]うことは簡単[かんたん]ではないが、その過程[かてい]で社会全体[しゃかいぜんたい]がより柔軟[じゅうなん]で豊[ゆた]かなものへと変[か]わっていくはずである。",
        "translationVi": "Cùng với sự gia tăng của cư dân nước ngoài, cụm từ 'chung sống đa văn hóa' được nhắc tới nhiều. Nhưng chỉ giới thiệu món ăn hay tham gia lễ hội thôi chưa đủ. Điều thực sự quan trọng không phải là né tránh xung đột do khác biệt ngôn ngữ và giá trị quan, mà là thái độ đối thoại để hai bên cùng xích lại gần nhau. Thừa nhận sự khác biệt không dễ nhưng quá trình đó giúp xã hội linh hoạt và phong phú hơn.",
        "keyVocab": ["多文化共生", "価値観", "摩擦", "歩み寄る"],
        "questions": [
            {
                "questionJp": "筆者が言う「本当に重要なこと」は何か。",
                "questionVi": "Điều tác giả cho là 'thực sự quan trọng' là gì?",
                "options": ["祭りを増やすこと", "摩擦を完全に避けること", "対話を通じて双方が歩み寄ること", "言葉を一つに統一すること"],
                "correctIndex": 2,
                "explanationVi": "Câu ba nói rõ: 「対話を通じて双方が歩み寄る姿勢だ。」"
            },
            {
                "questionJp": "違いを認め合うことで社会はどうなると述べているか。",
                "questionVi": "Xã hội sẽ thế nào khi thừa nhận sự khác biệt?",
                "options": ["対立が激しくなる", "柔軟で豊かな社会になる", "文化が消えてしまう", "変化がなくなる"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối dự đoán xã hội trở nên linh hoạt (柔軟) và phong phú (豊か) hơn."
            }
        ]
    },
    {
        "id": "read_n2_07",
        "level": "N2",
        "titleJp": "伝統工芸の継承",
        "titleVi": "Kế thừa nghề thủ công truyền thống",
        "passageJp": "後継者不足に悩む伝統工芸の分野で、近年、新しい試みが注目を集めている。昔ながらの技法を守りつつも、現代の生活様式に合うシンプルなデザインを取り入れ、海外市場や若年層に発信する取り組みである。伝統とは単に古い形を変えずに保存することではなく、時代に合わせて進化させながら受け継ぐものなのかもしれない。こうした柔軟な発想が、地域の産業を未来へとつなぐ鍵となっている。",
        "passageFurigana": "後継者[こうけいしゃ]不足[ぶそく]に悩[なや]む伝統工芸[でんとうこうげい]の分野[ぶんや]で、近年[きんねん]、新[あたら]しい試[こころ]みが注目[ちゅうもく]を集[あつ]めている。昔[むかし]ながらの技法[ぎほう]を守[まも]りつつも、現代[げんだい]の生活様式[せいかつようしき]に合[あ]うシンプルなデザインを取[と]り入[い]れ、海外市場[かいがいしじょう]や若年層[じゃくねんそう]に発信[はっしん]する取[と]り組[く]みである。伝統[でんとう]とは単[たん]に古[ふる]い形[かたち]を変[か]えずに保存[ほぞん]することではなく、時代[じだい]に合[あ]わせて進化[しんか]させながら受[う]け継[つ]ぐものなのかもしれない。こうした柔軟[じゅうなん]な発想[はっそう]が、地域[ちいき]の産業[さんぎょう]を未来[みらい]へとつなぐ鍵[かぎ]となっている。",
        "translationVi": "Trong lĩnh vực thủ công truyền thống đang thiếu người kế thừa, những thử nghiệm mới gần đây thu hút nhiều sự chú ý: vừa giữ kỹ thuật xưa, vừa đưa thiết kế tối giản hợp lối sống hiện đại để quảng bá tới giới trẻ và thị trường quốc tế. Truyền thống không chỉ là đóng băng nguyên dạng cũ mà có lẽ là tiếp nối bằng cách tiến hóa theo thời đại.",
        "keyVocab": ["後継者", "伝統工芸", "生活様式", "受け継ぐ"],
        "questions": [
            {
                "questionJp": "近年注目されている新しい試みはどれか。",
                "questionVi": "Thử nghiệm mới nào đang thu hút chú ý?",
                "options": ["技法を完全に捨てる", "現代に合うデザインを取り入れ若者や海外に発信する", "価格を十倍にする", "博物館だけに展示する"],
                "correctIndex": 1,
                "explanationVi": "Kết hợp kỹ thuật cổ truyền với thiết kế hiện đại hướng tới giới trẻ và nước ngoài."
            },
            {
                "questionJp": "筆者は「伝統」をどのように捉えているか。",
                "questionVi": "Tác giả nhìn nhận 'truyền thống' thế nào?",
                "options": ["変えずに保存するだけのもの", "時代に合わせ進化させつつ受け継ぐもの", "若い人には不要なもの", "海外では通用しないもの"],
                "correctIndex": 1,
                "explanationVi": "Câu ba thể hiện rõ quan điểm tiếp nối kèm tiến hóa theo thời đại."
            }
        ]
    },
    {
        "id": "read_n2_08",
        "level": "N2",
        "titleJp": "顧客クレームとの向き合い方",
        "titleVi": "Cách đối mặt với khiếu nại khách hàng",
        "passageJp": "サービス業において、顧客からのクレームは避けて通れないものだ。担当者にとっては心理的な負担が大きく、つい防御的な態度を取ってしまいがちである。しかし、厳しい指摘の裏には、商品や対応に対する期待や改善のヒントが隠されていることが多い。まずは相手の不満を誠実に受け止め、迅速に事実関係を確認する。こうした誠実な対応を積み重ねることで、かえって以前よりも強い信頼関係が築かれる場合も少なくない。",
        "passageFurigana": "サービス業[ぎょう]において、顧客[こきゃく]からのクレームは避[さ]けて通[とお]れないものだ。担当者[たんとうしゃ]にとっては心理的[しんりてき]な負担[ふたん]が大[おお]きく、つい防御的[ぼうぎょてき]な態度[たいど]を取[と]ってしまいがちである。しかし、厳[きび]しい指摘[してき]の裏[うら]には、商品[しょうひん]や対応[たいおう]に対[たい]する期待[きたい]や改善[かいぜん]のヒントが隠[かく]されていることが多[おお]い。まずは相手[あいて]の不満[ふまん]を誠実[せいじつ]に受[う]け止[と]め、迅速[じんそく]に事実関係[じじつかんけい]を確認[かくにん]する。こうした誠実[せいじつ]な対応[たいおう]を積[つ]み重[かさ]ねることで、かえって以前[いぜん]よりも強[つよ]い信頼関係[しんらいかんけい]が築[きず]かれる場合[ばあい]も少[すく]なくない。",
        "translationVi": "Trong ngành dịch vụ, lời phàn nàn của khách là điều khó tránh khỏi. Nhân viên phụ trách thường chịu áp lực tâm lý lớn nên dễ sinh thái độ phòng thủ. Nhưng đằng sau những góp ý gay gắt lại ẩn chứa kỳ vọng và gợi ý cải tiến. Trước tiên hãy tiếp nhận chân thành và xác minh sự việc nhanh chóng. Cách ứng xử nghiêm túc đó nhiều khi lại xây dựng được niềm tin bền chặt hơn trước.",
        "keyVocab": ["顧客", "負担", "誠実", "迅速"],
        "questions": [
            {
                "questionJp": "クレームの裏には何が隠されていると筆者は言うか。",
                "questionVi": "Đằng sau lời khiếu nại ẩn chứa điều gì?",
                "options": ["単なる悪意", "期待や改善のヒント", "競争会社の計画", "担当者のミスだけ"],
                "correctIndex": 1,
                "explanationVi": "Câu ba nêu: 「商品や対応に対する期待や改善のヒントが隠されていることが多い。」"
            },
            {
                "questionJp": "適切な対応を重ねるとどんな結果が期待できるか。",
                "questionVi": "Xử lý chân thành liên tục có thể mang lại kết quả gì?",
                "options": ["クレームがゼロになる", "以前より強い信頼関係が築かれる", "仕事が増えなくなる", "給料が下がる"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối ghi: 「かえって以前よりも強い信頼関係が築かれる場合も少なくない。」"
            }
        ]
    },
    {
        "id": "read_n2_09",
        "level": "N2",
        "titleJp": "都市部のヒートアイランド対策",
        "titleVi": "Biện pháp chống đảo nhiệt đô thị",
        "passageJp": "夏になると、都市部の気温が郊外より高くなるヒートアイランド現象が深刻化している。アスファルトの道路や高層ビルが熱をため込み、エアコンの排熱がさらに気温を押し上げるという悪循環が続いているからだ。これに対し、ビルの屋上や壁面を緑化する試みや、熱を吸収しにくい舗装材を導入する自治体が増えている。住民一人ひとりが冷房の設定温度を見直すことも含め、総合的な取り組みが求められている。",
        "passageFurigana": "夏[なつ]になると、都市部[としぶ]の気温[きおん]が郊外[こうがい]より高[たか]くなるヒートアイランド現象[げんしょう]が深刻化[しんこくか]している。アスファルトの道路[どうろ]や高層[こうそう]ビルが熱[ねつ]をため込[こ]み、エアコンの排熱[はいねつ]がさらに気温[きおん]を押[お]し上[あ]げるという悪循環[あくじゅんかん]が続[つづ]いているからだ。これに対[たい]し、ビルの屋上[おくじょう]や壁面[へきめん]を緑化[りょっか]する試[こころ]みや、熱[ねつ]を吸収[きゅうしゅう]しにくい舗装材[ほそうざい]を導入[どうにゅう]する自治体[じちたい]が増[ふ]えている。住民[じゅうみん]一人[ひとり]ひとりが冷房[れいぼう]の設定温度[せっていおんど]を見直[みなお]すことも含[ふく]め、総合的[そうごうてき]な取[と]り組[く]みが求[もと]められている。",
        "translationVi": "Vào mùa hè, hiện tượng đảo nhiệt khiến nhiệt độ đô thị cao hơn vùng ven ngày càng nghiêm trọng. Đường nhựa và cao ốc tích tụ nhiệt, kết hợp khí thải điều hòa đẩy nhiệt độ tăng thành vòng luẩn quẩn. Trước tình hình đó, nhiều chính quyền địa phương triển khai phủ xanh mái/tường nhà và dùng vật liệu lát đường khó hấp thụ nhiệt. Cần giải pháp tổng hợp, bao gồm cả ý thức chỉnh nhiệt độ điều hòa của mỗi người dân.",
        "keyVocab": ["郊外", "深刻化", "悪循環", "自治体"],
        "questions": [
            {
                "questionJp": "悪循環の内容として正しいのはどれか。",
                "questionVi": "Vòng luẩn quẩn được mô tả là gì?",
                "options": ["木が増えすぎて暑くなる", "ビルや道路が熱をため、エアコン排熱がさらに気温を上げる", "郊外から風が吹きすぎる", "雨ばかり降って湿気が上がる"],
                "correctIndex": 1,
                "explanationVi": "Câu hai mô tả cơ chế tích nhiệt + khí thải điều hòa."
            },
            {
                "questionJp": "住民個人に求められている行動は何か。",
                "questionVi": "Người dân cá nhân cần làm gì?",
                "options": ["屋上を自分で工事する", "冷房の設定温度を見直す", "都市から引っ越す", "車を全部売る"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối đề cập rõ: 「住民一人ひとりが冷房の設定温度を見直すことも含め」."
            }
        ]
    },
    {
        "id": "read_n2_10",
        "level": "N2",
        "titleJp": "ボランティアと自己満足",
        "titleVi": "Tình nguyện và sự thỏa mãn cá nhân",
        "passageJp": "災害時の支援活動に対して、「結局は自己満足にすぎないのではないか」という批判が向けられることがある。しかし、仮に出発点が自己満足だったとしても、実際に被災者の助けとなり、現場で感謝される行動であれば、その価値を否定する必要はないと私は考える。むしろ、動機が純粋かどうかを過度に気にして行動をためらうことの方が惜しい。大切なのは、現場のニーズを尊重しつつ、無理なく継続できる形で支援を届けることである。",
        "passageFurigana": "災害時[さいがいじ]の支援活動[しえんかつどう]に対[たい]して、「結局[けっきょく]は自己満足[じこまんぞく]にすぎないのではないか」という批判[ひはん]が向[む]けられることがある。しかし、仮[かり]に出発点[しゅっぱつてん]が自己満足[じこまんぞく]だったとしても、実際[じっさい]に被災者[ひさいしゃ]の助[たす]けとなり、現場[げんば]で感謝[かんしゃ]される行動[こうどう]であれば、その価値[かち]を否定[ひてい]する必要[ひつよう]はないと私[わたし]は考[かんが]える。むしろ、動機[どうき]が純粋[じゅんすい]かどうかを過度[かど]に気[き]にして行動[こうどう]をためらうことの方[ほう]が惜[お]しい。大切[たいせつ]なのは、現場[げんば]のニーズを尊重[そんちょう]しつつ、無理[むり]なく継続[けいぞく]できる形[かたち]で支援[しえん]を届[とど]けることである。",
        "translationVi": "Hoạt động cứu trợ khi thiên tai đôi lúc bị phê phán là 'rốt cuộc chỉ để tự thỏa mãn'. Tuy nhiên tôi nghĩ dù xuất phát điểm có là vậy, nếu hành động thực sự giúp ích cho người bị nạn thì không cần phủ nhận giá trị đó. Ngược lại, quá bận tâm động cơ có thuần khiết hay không rồi chần chừ mới đáng tiếc. Quan trọng là tôn trọng nhu cầu thực tế và hỗ trợ bền bỉ vừa sức.",
        "keyVocab": ["支援活動", "自己満足", "被災者", "動機"],
        "questions": [
            {
                "questionJp": "筆者が「惜しい」と考えているのは何か。",
                "questionVi": "Điều gì tác giả thấy 'đáng tiếc'?",
                "options": ["寄付金が多すぎること", "動機を気にしすぎて行動をためらうこと", "被災地が遠すぎること", "支援が長く続くこと"],
                "correctIndex": 1,
                "explanationVi": "Câu ba nêu: 「動機が純粋かどうかを過度に気にして行動をためらうことの方が惜しい。」"
            },
            {
                "questionJp": "支援活動で大切な姿勢はどれか。",
                "questionVi": "Thái độ quan trọng trong hoạt động cứu trợ là gì?",
                "options": ["一度に全部のお金を使う", "現場のニーズを尊重し無理なく続ける", "動機の純粋さだけを見る", "自分のやりたいことだけやる"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối tổng kết hai yếu tố: tôn trọng nhu cầu thực tế và duy trì vừa sức."
            }
        ]
    },

    # ==================== N1 (10) ====================
    {
        "id": "read_n1_01",
        "level": "N1",
        "titleJp": "曖昧さと日本語の美意識",
        "titleVi": "Tính mơ hồ và mỹ cảm tiếng Nhật",
        "passageJp": "日本語表現の特質として、しばしば「曖昧さ」が挙げられる。結論を最後まで明言せず、相手の察しに委ねる語り口は、明確な論理展開を重んじる文化圏からは誤解を招きやすいと評されることもある。しかし、言葉にしきらないことで生じる「余情」こそが、対立を回避しつつ相手の心情を汲み取る高度な配慮として機能してきた側面を見逃してはならない。現代の国際社会にあっては、状況に応じて明確な主張と繊細な表現の双方を使いこなす言語的柔軟性が不可欠である。",
        "passageFurigana": "日本語表現[にほんごひょうげん]の特質[とくしつ]として、しばしば「曖昧[あいまい]さ」が挙[あ]げられる。結論[けつろん]を最後[さいご]まで明言[めいげん]せず、相手[あいて]の察[さっ]しに委[ゆだ]ねる語[かた]り口[ぐち]は、明確[めいかく]な論理展開[ろんりてんかい]を重[おも]んじる文化圏[ぶんかけん]からは誤解[ごかい]を招[まね]きやすいと評[ひょう]されることもある。しかし、言葉[ことば]にしきらないことで生[しょう]じる「余情[よじょう]」こそが、対立[たいりつ]を回避[かいひ]しつつ相手[あいて]の心情[しんじょう]を汲[く]み取[と]る高度[こうど]な配慮[はいりょ]として機能[きのう]してきた側面[そくめん]を見逃[みのが]してはならない。現代[げんだい]の国際社会[こくさいしゃかい]にあっては、状況[じょうきょう]に応[おう]じて明確[めいかく]な主張[しゅちょう]と繊細[せんさい]な表現[ひょうげん]の双方[そうほう]を使[つか]いこなす言語的[げんごてき]柔軟性[じゅうなんせい]が不可欠[ふかけつ]である。",
        "translationVi": "Đặc trưng của tiếng Nhật thường được nhắc tới là 'tính mơ hồ'. Cách nói không khẳng định kết luận đến phút cuối, phó mặc cho sự tinh ý của đối phương, đôi khi bị các nền văn hóa trọng logic rõ ràng đánh giá là dễ gây hiểu lầm. Tuy vậy không thể bỏ qua khía cạnh 'dư vị' tinh tế giúp tránh xung đột và thấu cảm tâm lý người nghe. Trong xã hội quốc tế hiện nay, linh hoạt ngôn ngữ để vận dụng cả sự thẳng thắn lẫn tinh tế là điều tất yếu.",
        "keyVocab": ["曖昧", "明言", "余情", "言語的"],
        "questions": [
            {
                "questionJp": "日本語の曖昧さの肯定的な側面として挙げられているのは何か。",
                "questionVi": "Khía cạnh tích cực nào của tính mơ hồ được nêu ra?",
                "options": ["誰でもすぐ習得できる", "対立を回避し相手の心情を汲み取る配慮として機能する", "会議時間が短縮される", "文字数が減る"],
                "correctIndex": 1,
                "explanationVi": "Dư vị không nói hết lời giúp tránh đối đầu và thấu hiểu cảm xúc đối phương."
            },
            {
                "questionJp": "国際社会で求められる姿勢はどれか。",
                "questionVi": "Thái độ nào được đòi hỏi trong xã hội quốc tế?",
                "options": ["常に曖昧な表現のみを使う", "明確な主張に完全に切り替える", "状況に応じ明確な主張と繊細な表現を使い分ける", "言語の違いを無視する"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối nêu: 「明確な主張と繊細な表現の双方を使いこなす言語的柔軟性が不可欠である。」"
            },
            {
                "questionJp": "筆者の文章全体の立場に最も近いのはどれか。",
                "questionVi": "Lập trường tổng thể của tác giả gần nhất với nhận định nào?",
                "options": ["批判的", "全面的賛美", "多面的・均衡的", "無関心"],
                "correctIndex": 2,
                "explanationVi": "Tác giả nhìn nhận cả nhược điểm lẫn giá trị văn hóa của tính mơ hồ để đề xuất sự cân bằng."
            }
        ]
    },
    {
        "id": "read_n1_02",
        "level": "N1",
        "titleJp": "技術革新と人間の尊厳",
        "titleVi": "Cách tân công nghệ và phẩm giá con người",
        "passageJp": "自動化やアルゴリズムの高度化が進むにつれ、かつて人間に固有と信じられていた判断や創作の領域まで機械に侵食されつつある。効率や正確性の面で人間が機械に太刀打ちできない場面は今後ますます増えるであろう。だからこそ問われるべきは、「機械にできるか否か」ではなく、「人間にしか引き受けられない責任と意味とは何か」という根源的な問いである。結果に対する覚悟や他者への共感に根ざした意思決定を放棄しない限り、技術の進歩は人間を脅かすのではなく、むしろその可能性を拡張する契機となり得る。",
        "passageFurigana": "自動化[じどうか]やアルゴリズムの高度化[こうどか]が進[すす]むにつれ、かつて人間[にんげん]に固有[こゆう]と信[しん]じられていた判断[はんだん]や創作[そうさく]の領域[りょういき]まで機械[きかい]に侵食[しんしょく]されつつある。効率[こうりつ]や正確性[せいかくせい]の面[めん]で人間[にんげん]が機械[きかい]に太刀打[たちう]ちできない場面[ばめん]は今後[こんご]ますます増[ふ]えるであろう。だからこそ問[と]われるべきは、「機械[きかい]にできるか否[いな]か」ではなく、「人間[にんげん]にしか引[ひ]き受[う]けられない責任[せきにん]と意味[いみ]とは何[なに]か」という根源的[こんげんてき]な問[と]いである。結果[けっか]に対[たい]する覚悟[かくご]や他者[たしゃ]への共感[きょうかん]に根[ね]ざした意思決定[いしけってい]を放棄[ほうき]しない限[かぎ]り、技術[ぎじゅつ]の進歩[しんぽ]は人間[にんげん]を脅[おびや]かすのではなく、むしろその可能性[かのうせい]を拡張[かくちょう]する契機[けいき]となり得[う]る。",
        "translationVi": "Khi tự động hóa và thuật toán phát triển cao, ngay cả lĩnh vực phán đoán và sáng tạo vốn được tin là đặc quyền của con người cũng đang bị máy móc xâm lấn. Sẽ ngày càng nhiều tình huống con người không sánh kịp máy về hiệu suất và độ chính xác. Do đó câu hỏi cần đặt ra không phải 'máy có làm được không' mà là 'trách nhiệm và ý nghĩa nào chỉ con người mới gánh vác được'. Chỉ cần không từ bỏ quyền quyết định gắn với sự thấu cảm và dám chịu trách nhiệm, công nghệ sẽ mở rộng tiềm năng con người thay vì đe dọa.",
        "keyVocab": ["侵食", "太刀打ち", "根源的", "放棄"],
        "questions": [
            {
                "questionJp": "筆者が今後問われるべきだとする問いは何か。",
                "questionVi": "Câu hỏi cốt lõi tác giả cho rằng cần đặt ra là gì?",
                "options": ["機械の性能をどこまで抑えるか", "人間にしか引き受けられない責任と意味とは何か", "効率をさらに倍増させる方法", "AIを全面禁止できるか"],
                "correctIndex": 1,
                "explanationVi": "Tác giả nêu rõ câu hỏi căn nguyên nằm ở trách nhiệm và ý nghĩa thuộc về con người."
            },
            {
                "questionJp": "技術進歩が人間の可能性を広げる条件は何か。",
                "questionVi": "Điều kiện để công nghệ mở rộng tiềm năng con người là gì?",
                "options": ["すべての仕事を機械に任せること", "覚悟や共感に根ざした意思決定を放棄しないこと", "正確性の競争で機械に勝つこと", "創作活動をやめること"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối ghi rõ: 「覚悟や他者への共感に根ざした意思決定を放棄しない限り」."
            },
            {
                "questionJp": "人間が機械に及ばない場面が増えると筆者が挙げている側面はどれか。",
                "questionVi": "Khía cạnh nào con người khó sánh kịp máy móc hơn?",
                "options": ["共感と覚悟", "効率と正確性", "責任の引き受け", "倫理的判断"],
                "correctIndex": 1,
                "explanationVi": "Câu hai chỉ rõ: 「効率や正確性の面で人間が機械に太刀打ちできない場面」."
            }
        ]
    },
    {
        "id": "read_n1_03",
        "level": "N1",
        "titleJp": "公共空間のあり方",
        "titleVi": "Bản chất của không gian công cộng",
        "passageJp": "公園や図書館といった公共空間は、単に無料で滞在できる場所にとどまらず、異なる背景を持つ人々が偶発的に交差し、互いの存在を認識し合う社会インフラである。しかし近年、商業化の波や過度な利用制限によって、居場所としての寛容さが急速に失われつつある。騒音や安全確保の観点から一定の規律は必要だが、排除を優先した空間づくりは、長期的には地域の連帯感を損ない、ひいては孤立を深める結果を招きかねない。",
        "passageFurigana": "公園[こうえん]や図書館[としょかん]といった公共空間[こうきょうくうかん]は、単[たん]に無料[むりょう]で滞在[たいざい]できる場所[ばしょ]にとどまらず、異[こと]なる背景[はいけい]を持[も]つ人々[ひとびと]が偶発的[ぐうはつてき]に交差[こうさ]し、互[たが]いの存在[そんざい]を認識[にんしき]し合[あ]う社会[しゃかい]インフラである。しかし近年[きんねん]、商業化[しょうぎょうか]の波[なみ]や過度[かど]な利用制限[りようせいげん]によって、居場所[いばしょ]としての寛容[かんよう]さが急速[きゅうそく]に失[うしな]われつつある。騒音[そうおん]や安全確保[あんぜんかくほ]の観点[かんてん]から一定[いってい]の規律[きりつ]は必要[ひつよう]だが、排除[はいじょ]を優先[ゆうせん]した空間[くうかん]づくりは、長期的[ちょうきてき]には地域[ちいき]の連帯感[れんたいかん]を損[そこ]ない、ひいては孤立[こりつ]を深[ふか]める結果[けっか]を招[まね]きかねない。",
        "translationVi": "Không gian công cộng như công viên hay thư viện không đơn thuần là nơi lưu trú miễn phí, mà còn là hạ tầng xã hội giúp người từ nhiều tầng lớp tình cờ gặp gỡ và nhận diện lẫn nhau. Tuy nhiên gần đây làn sóng thương mại hóa và quy định quá khắt khe đang làm mất dần sự bao dung vốn có. Dù cần kỷ luật nhất định, việc ưu tiên loại trừ sẽ phá vỡ tình đoàn kết cộng đồng và đào sâu sự cô lập về lâu dài.",
        "keyVocab": ["公共空間", "偶発的", "寛容", "連帯感"],
        "questions": [
            {
                "questionJp": "筆者が公共空間の本質として挙げているのは何か。",
                "questionVi": "Bản chất không gian công cộng tác giả nêu ra là gì?",
                "options": ["利益を生む商業施設", "異なる背景の人々が交差し存在を認め合う基盤", "静かに一人で働く個室", "観光客専用の場所"],
                "correctIndex": 1,
                "explanationVi": "Câu đầu định nghĩa rõ vai trò hạ tầng xã hội giúp mọi người giao thoa."
            },
            {
                "questionJp": "「排除を優先した空間づくり」がもたらす危険はどれか。",
                "questionVi": "Nguy cơ của việc ưu tiên loại trừ là gì?",
                "options": ["利用者が増えすぎる", "地域の連帯感が損なわれ孤立が深まる", "施設の維持費がなくなる", "商業化が止まる"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối nêu thẳng hậu quả dài hạn là xói mòn gắn kết và tăng cô lập."
            }
        ]
    },
    {
        "id": "read_n1_04",
        "level": "N1",
        "titleJp": "歴史を学ぶ意義",
        "titleVi": "Ý nghĩa của việc học lịch sử",
        "passageJp": "歴史の学習を、年号や人名を暗記する退屈な作業と捉える人は少なくない。だが本来、歴史を紐解く最大の意義は、現在の価値観や制度が決して普遍的なものではなく、幾多の選択と偶然の産物であるという相対的な視点を得る点にある。過去の人々が直面した葛藤や誤謬を自らの延長線上に置いて捉えるとき、私たちは目先の風潮に流されず、より長期的で複眼的な判断を下す力を養うことができるのだ。",
        "passageFurigana": "歴史[れきし]の学習[がくしゅう]を、年号[ねんごう]や人名[じんめい]を暗記[あんき]する退屈[たいくつ]な作業[さぎょう]と捉[とら]える人[ひと]は少[すく]なくない。だが本来[ほんらい]、歴史[れきし]を紐解[ひもと]く最大[さいだい]の意義[いぎ]は、現在[げんざい]の価値観[かちかん]や制度[せいど]が決[けっ]して普遍的[ふへんてき]なものではなく、幾多[いくた]の選択[せんたく]と偶然[ぐうぜん]の産物[さんぶつ]であるという相対的[そうたいてき]な視点[してん]を得[え]る点[てん]にある。過去[かこ]の人々[ひとびと]が直面[ちょくめん]した葛藤[かっとう]や誤謬[ごびゅう]を自[みずか]らの延長線上[えんちょうせんじょう]に置[お]いて捉[とら]えるとき、私[わたし]たちは目先[めさき]の風潮[ふうちょう]に流[なが]されず、より長期的[ちょうきてき]で複眼的[ふくがんてき]な判断[はんだん]を下[くだ]す力[ちから]を養[やしな]うことができるのだ。",
        "translationVi": "Không ít người coi học lịch sử chỉ là việc học vẹt niên hiệu và tên người nhàm chán. Nhưng ý nghĩa lớn nhất thực sự là có được góc nhìn tương đối rằng hệ giá trị và thể chế hiện nay không hề bất biến mà là kết quả của vô vàn lựa chọn và ngẫu nhiên. Nhìn nhận giằng xé và sai lầm của người xưa như nối tiếp chính hiện tại giúp ta không chạy theo trào lưu nhất thời mà rèn năng lực phán đoán đa chiều, dài hạn.",
        "keyVocab": ["紐解く", "普遍的", "相対的", "葛藤"],
        "questions": [
            {
                "questionJp": "現在の価値観や制度について筆者はどう捉えているか。",
                "questionVi": "Tác giả nhìn nhận hệ giá trị và thể chế hiện tại thế nào?",
                "options": ["永遠に変わらない普遍的なもの", "選択と偶然から生まれた相対的なもの", "昔より完全に劣っているもの", "暗記すれば理解できるもの"],
                "correctIndex": 1,
                "explanationVi": "Câu hai khẳng định chúng không phổ quát bất biến mà là sản phẩm của lựa chọn và ngẫu nhiên."
            },
            {
                "questionJp": "過去を学ぶことで養われる力は何か。",
                "questionVi": "Học lịch sử bồi dưỡng năng lực nào?",
                "options": ["年号を速く暗記する力", "目先の流行に乗る力", "長期的・複眼的な判断力", "他人の意見を否定する力"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối nêu: 「より長期的で複眼的な判断を下す力を養うことができるのだ。」"
            }
        ]
    },
    {
        "id": "read_n1_05",
        "level": "N1",
        "titleJp": "過剰な自己責任論の危うさ",
        "titleVi": "Mối nguy của chủ nghĩa tự chịu trách nhiệm thái quá",
        "passageJp": "困窮や失敗の要因をすべて個人の努力不足に帰着させる「自己責任論」が蔓延する社会では、他者への連帯や公的支援の必要性が軽視されがちになる。もちろん、主体的な選択に相応の責任が伴うという原則自体は否定されるべきではない。だが、人は生まれ育った環境や予期せぬ不運といった、個人の意思だけでは到底制御し得ない諸条件に深く規定されている。脆弱さを抱えることを恥じず、相互に支え合う仕組みを築いてこそ、社会全体の持続可能性が担保されるのである。",
        "passageFurigana": "困窮[こんきゅう]や失敗[しっぱい]の要因[よういん]をすべて個人[こじん]の努力不足[どりょくぶそく]に帰着[きちゃく]させる「自己責任論[じこせきにんろん]」が蔓延[まんえん]する社会[しゃかい]では、他者[たしゃ]への連帯[れんたい]や公的支援[こうてきしえん]の必要性[ひつようせい]が軽視[けいし]されがちになる。もちろん、主体的[しゅたいてき]な選択[せんたく]に相応[そうおう]の責任[せきにん]が伴[ともな]うという原則[げんそく]自体[じたい]は否定[ひてい]されるべきではない。だが、人[ひと]は生[う]まれ育[そだ]った環境[かんきょう]や予期[よき]せぬ不運[ふうん]といった、個人[こじん]の意思[いし]だけでは到底[とうてい]制御[せいぎょ]し得[え]ない諸条件[しょじょうけん]に深[ふか]く規定[きてい]されている。脆弱[ぜいじゃく]さを抱[かか]えることを恥[は]じず、相互[そうご]に支[ささ]え合[あ]う仕組[しく]みを築[きず]いてこそ、社会全体[しゃかいぜんたい]の持続可能性[じぞくかのうせい]が担保[たんぽ]されるのである。",
        "translationVi": "Trong một xã hội tràn lan quan điểm quy kết mọi khó khăn, thất bại cho việc cá nhân thiếu nỗ lực, sự đoàn kết và hỗ trợ công cộng dễ bị coi nhẹ. Tất nhiên nguyên tắc lựa chọn đi kèm trách nhiệm là không sai. Song con người còn bị chi phối sâu sắc bởi hoàn cảnh xuất thân và vận rủi bất ngờ ngoài tầm kiểm soát ý chí. Chỉ khi không xấu hổ trước sự mong manh và biết xây dựng cơ chế tương trợ thì xã hội mới bền vững.",
        "keyVocab": ["帰着", "蔓延", "制御", "脆弱"],
        "questions": [
            {
                "questionJp": "自己責任論が蔓延すると何が軽視されがちか。",
                "questionVi": "Khi quan điểm tự chịu trách nhiệm thái quá lan rộng, điều gì dễ bị xem nhẹ?",
                "options": ["個人の自由", "他者への連帯や公的支援", "努力すること", "経済成長"],
                "correctIndex": 1,
                "explanationVi": "Câu đầu nói rõ: 「他者への連帯や公的支援の必要性が軽視されがちになる。」"
            },
            {
                "questionJp": "社会全体の持続可能性を保つために必要なことは何か。",
                "questionVi": "Điều gì cần thiết để đảm bảo tính bền vững xã hội?",
                "options": ["公的支援を廃止する", "すべて個人の努力で解決させる", "脆弱さを認め相互に支え合う仕組みを築く", "不運な人を区別する"],
                "correctIndex": 2,
                "explanationVi": "Câu cuối khẳng định vai trò của hệ thống tương trợ khi biết chấp nhận điểm yếu con người."
            },
            {
                "questionJp": "筆者が「否定されるべきではない」とする原則は何か。",
                "questionVi": "Nguyên tắc nào tác giả cho rằng không nên phủ nhận?",
                "options": ["すべての失敗は運だけで決まる", "主体的な選択には相応の責任が伴う", "公的支援は不要である", "努力は一切報われない"],
                "correctIndex": 1,
                "explanationVi": "Câu hai khẳng định rõ nguyên tắc lựa chọn đi đôi với trách nhiệm."
            }
        ]
    },
    {
        "id": "read_n1_06",
        "level": "N1",
        "titleJp": "翻訳という創造行為",
        "titleVi": "Dịch thuật như một hành vi sáng tạo",
        "passageJp": "翻訳とは、ある言語の単語を別の言語に機械的に置き換える作業であると誤解されがちだ。しかしながら、語彙の背後にある歴史的文脈や音の響き、さらには文化特有の行間までも含めて再構築しなければ、原文が持つ本来の生命力は伝わらない。ゆえに優れた翻訳者は、忠実さと自由さの狭間で絶えず葛藤しながら、読者の母語の中に新たな表現世界を切り拓く「もう一人の作者」であると言うことができる。",
        "passageFurigana": "翻訳[ほんやく]とは、ある言語[げんご]の単語[たんご]を別[べつ]の言語[げんご]に機械的[きかいてき]に置[お]き換[か]える作業[さぎょう]であると誤解[ごかい]されがちだ。しかしながら、語彙[ごい]の背後[はいご]にある歴史的[れきしてき]文脈[ぶんみゃく]や音[おと]の響[ひび]き、さらには文化[ぶんか]特有[とくゆう]の行間[ぎょうかん]までも含[ふく]めて再構築[さいこうちく]しなければ、原文[げんぶん]が持[も]つ本来[ほんらい]の生命力[せいめいりょく]は伝[つた]わらない。ゆえに優[すぐ]れた翻訳者[ほんやくしゃ]は、忠実[ちゅうじつ]さと自由[じゆう]さの狭間[はざま]で絶[た]えず葛藤[かっとう]しながら、読者[どくしゃ]の母語[ぼご]の中[なか]に新[あら]たな表現世界[ひょうげんせかい]を切[き]り拓[ひら]く「もう一人[ひとり]の作者[さくしゃ]」であると言[い]うことができる。",
        "translationVi": "Dịch thuật thường bị hiểu lầm là thao tác thay thế từ vựng máy móc giữa hai ngôn ngữ. Tuy vậy nếu không tái cấu trúc cả bối cảnh lịch sử, âm hưởng và những ẩn ý văn hóa đằng sau từ ngữ thì sức sống nguyên bản sẽ không truyền tải được. Do đó dịch giả giỏi, trong nỗi giằng xé giữa trung thành và phóng khoáng, chính là 'tác giả thứ hai' mở ra thế giới biểu đạt mới trong ngôn ngữ mẹ đẻ của người đọc.",
        "keyVocab": ["機械的", "行間", "再構築", "狭間"],
        "questions": [
            {
                "questionJp": "優れた翻訳者が「もう一人の作者」と呼ばれる理由は何か。",
                "questionVi": "Vì sao dịch giả giỏi được gọi là 'tác giả thứ hai'?",
                "options": ["原文を無視して書き換えるから", "文脈や文化を含めて再構築し新世界を開くから", "機械より速く訳せるから", "母語しか使わないから"],
                "correctIndex": 1,
                "explanationVi": "Dịch giả tái tạo cả chiều sâu văn hóa, âm điệu và bối cảnh trong ngôn ngữ đích."
            },
            {
                "questionJp": "原文の本来の生命力を伝えるために不可欠なものは何か。",
                "questionVi": "Điều không thể thiếu để truyền tải sức sống nguyên bản?",
                "options": ["単語の一対一対応", "歴史的文脈・響き・行間の再構築", "短い文に要約すること", "専門用語を削ること"],
                "correctIndex": 1,
                "explanationVi": "Câu hai chỉ rõ ba yếu tố bối cảnh lịch sử, âm hưởng và ẩn ý giữa các dòng."
            }
        ]
    },
    {
        "id": "read_n1_07",
        "level": "N1",
        "titleJp": "情報過多と沈黙の価値",
        "titleVi": "Bội thực thông tin và giá trị của sự im lặng",
        "passageJp": "二十四時間絶え間なくニュースや他者の意見が流れ込む現代において、私たちは「知らなければならない」という強迫観念に追い立てられている。しかし、断片的な情報を際限なく摂取し続けたところで、思考が深まるわけでは決してない。むしろ、意識的に情報源から距離を置き、静寂の中で自らと対話する時間を持つことこそ、雑多な刺激に振り回されず本質を見抜くための条件となり得るのである。",
        "passageFurigana": "二十四時間[にじゅうよじかん]絶[た]え間[ま]なくニュースや他者[たしゃ]の意見[いけん]が流[なが]れ込[こ]む現代[げんだい]において、私[わたし]たちは「知[し]らなければならない」という強迫観念[きょうはくかんねん]に追[お]い立[た]てられている。しかし、断片的[だんぺんてき]な情報[じょうほう]を際限[さいげん]なく摂取[せっしゅ]し続[つづ]けたところで、思考[しこう]が深[ふか]まるわけでは決[けっ]してない。むしろ、意識的[いしきてき]に情報源[じょうほうげん]から距離[きょり]を置[お]き、静寂[せいじゃく]の中[なか]で自[みずか]らと対話[たいわ]する時間[じかん]を持[も]つことこそ、雑多[ざった]な刺激[しげき]に振[ふ]り回[まわ]されず本質[ほんしつ]を見抜[みぬ]くための条件[じょうけん]となり得[う]るのである。",
        "translationVi": "Trong thời đại tin tức và ý kiến tràn ngập 24/24, ta dễ bị thôi thúc bởi nỗi ám ảnh 'phải biết'. Nhưng việc nạp vô hạn thông tin rời rạc không hề làm tư duy sâu sắc hơn. Ngược lại, chủ động tách khỏi nguồn tin để đối thoại với chính mình trong tĩnh lặng mới là điều kiện giúp ta nhìn thấu bản chất mà không bị kích thích tạp nham chi phối.",
        "keyVocab": ["強迫観念", "断片的", "静寂", "見抜く"],
        "questions": [
            {
                "questionJp": "情報を際限なく摂取し続けるとどうなると筆者は言うか。",
                "questionVi": "Tác giả nói sao về việc nạp thông tin không giới hạn?",
                "options": ["思考が深まる", "思考が深まるわけではない", "記憶力が倍増する", "不安が完全に消える"],
                "correctIndex": 1,
                "explanationVi": "Câu hai phủ định rõ ràng: 「思考が深まるわけでは決してない。」"
            },
            {
                "questionJp": "本質を見抜くための条件として挙げられているのは何か。",
                "questionVi": "Điều kiện để nhìn thấu bản chất là gì?",
                "options": ["より多くのニュースを読む", "情報源から意識的に距離を置き静寂の中で考える", "常に他者の意見に従う", "記憶をすべて消す"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối khuyên chủ động rời xa nguồn tin để tĩnh tâm suy ngẫm."
            }
        ]
    },
    {
        "id": "read_n1_08",
        "level": "N1",
        "titleJp": "都市設計と歩行者の視点",
        "titleVi": "Quy hoạch đô thị từ góc nhìn người đi bộ",
        "passageJp": "二十世紀後半の都市開発は、自動車の円滑な通行を最優先課題として進められてきた。その結果、郊外の移動効率は飛躍的に向上したものの、かつて街角に存在したにぎわいや偶然の出会いは次第に失われていった。近年、世界各国の都市で車線を縮小し歩道を拡張する政策が相次いでいるのは、人間の歩行速度においてこそ街の魅力や地域経済の活力が再発見されるという認識が広まったからにほかならない。",
        "passageFurigana": "二十世紀[にじゅっせいき]後半[こうはん]の都市開発[としかいはつ]は、自動車[じどうしゃ]の円滑[えんかつ]な通行[つうこう]を最優先課題[さいゆうせんかだい]として進[すす]められてきた。その結果[けっか]、郊外[こうがい]の移動効率[いどうこうりつ]は飛躍的[ひやくてき]に向上[こうじょう]したものの、かつて街角[まちかど]に存在[そんざい]したにぎわいや偶然[ぐうぜん]の出会[であ]いは次第[しだい]に失[うしな]われていった。近年[きんねん]、世界各国[せかいかっこく]の都市[とし]で車線[しゃせん]を縮小[しゅくしょう]し歩道[ほどう]を拡張[かくちょう]する政策[せいさく]が相次[あいつ]いでいるのは、人間[にんげん]の歩行速度[ほこうそくど]においてこそ街[まち]の魅力[みりょく]や地域経済[ちいきけいざい]の活力[かつりょく]が再発見[さいはっけん]されるという認識[にんしき]が広[ひろ]まったからにほかならない。",
        "translationVi": "Quy hoạch đô thị nửa sau thế kỷ 20 ưu tiên tối đa sự thông suốt của ô tô. Kết quả tuy nâng vọt hiệu quả di chuyển vùng ven nhưng lại đánh mất sự nhộn nhịp góc phố và những cuộc gặp tình cờ. Gần đây nhiều thành phố thu hẹp làn xe, mở rộng vỉa hè chính bởi nhận thức rằng chỉ ở tốc độ đi bộ, sức hấp dẫn đô thị và sinh lực kinh tế địa phương mới được khám phá lại.",
        "keyVocab": ["円滑", "飛躍的", "拡張", "活力"],
        "questions": [
            {
                "questionJp": "自動車優先の開発がもたらした失われたものは何か。",
                "questionVi": "Phát triển ưu tiên ô tô làm mất đi điều gì?",
                "options": ["高速道路の安全性", "街角のにぎわいや偶然の出会い", "郊外の住宅数", "車の販売台数"],
                "correctIndex": 1,
                "explanationVi": "Câu hai nêu rõ sự biến mất của nhịp sống góc phố và các cuộc gặp tình cờ."
            },
            {
                "questionJp": "近年、歩道を拡張する政策が増えている理由は何か。",
                "questionVi": "Vì sao gần đây chính sách mở rộng vỉa hè gia tăng?",
                "options": ["車を作る資源が尽きたから", "歩行速度で街の魅力や経済活力が再発見されると認識されたから", "郊外をなくすため", "通勤時間をゼロにするため"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối giải thích bằng 〜にほかならない."
            }
        ]
    },
    {
        "id": "read_n1_09",
        "level": "N1",
        "titleJp": "科学的不確実性と市民の判断",
        "titleVi": "Tính bất định khoa học và phán đoán của công dân",
        "passageJp": "未知の感染症や気候変動といった現代的課題に直面するとき、人々は科学に対して「絶対的な正解」を即座に提示してくれるよう求めがちだ。しかし科学とは本来、仮説と検証を繰り返しながら真理へ漸近していく動的な営みであり、常に一定の不確実性を内包している。専門家の見解が更新されることを「迷走」と断じて不信に陥るのではなく、不確実性を前提に情報を読み解き、合意形成に参加する市民的リテラシーの涵養こそが急務である。",
        "passageFurigana": "未知[みち]の感染症[かんせんしょう]や気候変動[きこうへんどう]といった現代的[げんだいてき]課題[かだい]に直面[ちょくめん]するとき、人々[ひとびと]は科学[かがく]に対[たい]して「絶対的[ぜったいてき]な正解[せいかい]」を即座[そくざ]に提示[ていじ]してくれるよう求[もと]めがちだ。しかし科学[かがく]とは本来[ほんらい]、仮説[かせつ]と検証[けんしょう]を繰[く]り返[かえ]しながら真理[しんり]へ漸近[ぜんきん]していく動的[どうてき]な営[いとな]みであり、常[つね]に一定[いってい]の不確実性[ふかくじつせい]を内包[ないほう]している。専門家[せんもんか]の見解[けんかい]が更新[こうしん]されることを「迷走[めいそう]」と断[だん]じて不信[ふしん]に陥[おちい]るのではなく、不確実性[ふかくじつせい]を前提[ぜんてい]に情報[じょうほう]を読[よ]み解[と]き、合意形成[ごういけいせい]に参加[さんか]する市民的[しみんてき]リテラシーの涵養[かんよう]こそが急務[きゅうむ]である。",
        "translationVi": "Khi đối mặt dịch bệnh mới hay biến đổi khí hậu, con người thường đòi hỏi khoa học lập tức đưa ra 'đáp án tuyệt đối'. Nhưng khoa học vốn là quá trình vận động lặp đi lặp lại giả thuyết và kiểm chứng để tiệm cận chân lý, luôn chứa đựng sự bất định nhất định. Thay vì gán mác 'mất phương hướng' khi chuyên gia cập nhật nhận định, cấp bách hơn cả là bồi dưỡng năng lực đọc hiểu và đồng thuận xã hội dựa trên tiền đề bất định.",
        "keyVocab": ["不確実性", "検証", "内包", "合意形成"],
        "questions": [
            {
                "questionJp": "筆者は科学をどのようなものと定義しているか。",
                "questionVi": "Tác giả định nghĩa khoa học là gì?",
                "options": ["絶対的な正解を即座に示す体系", "仮説と検証を繰り返し真理へ近づく動的な営み", "一度決まったら変わらない規則", "市民とは無関係な専門領域"],
                "correctIndex": 1,
                "explanationVi": "Câu hai mô tả khoa học là tiến trình động lặp lại giả thuyết và kiểm chứng."
            },
            {
                "questionJp": "専門家の見解が更新された際、市民に求められる態度はどれか。",
                "questionVi": "Khi quan điểm chuyên gia cập nhật, công dân nên có thái độ gì?",
                "options": ["直ちに科学を否定する", "不確実性を前提に情報を読み解き合意形成に参加する", "すべての発表を無視する", "過去の意見だけに固執する"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối nêu rõ yêu cầu bồi dưỡng năng lực công dân (市民的リテラシー)."
            }
        ]
    },
    {
        "id": "read_n1_10",
        "level": "N1",
        "titleJp": "老いという成熟の過程",
        "titleVi": "Tuổi già như một quá trình trưởng thành",
        "passageJp": "とかく現代社会は、若さや生産性の高さばかりを至上の価値として称賛し、老いを単なる「衰え」や「喪失」としてネガティブに捉えがちである。しかし、年齢を重ねることは身体機能の低下を伴う一方で、長年の経験に裏打ちされた洞察力や、利害を超えて物事を俯瞰する穏やかな視座を培う過程でもある。老いを排除すべき欠損ではなく人生の成熟期として肯定的に位置づけるとき、世代を超えた豊かな循環が生まれ、誰もが安心して年を重ねられる社会へと近づくに違いない。",
        "passageFurigana": "とかく現代社会[げんだいしゃかい]は、若[わか]さや生産性[せいさんせい]の高[たか]さばかりを至上[しじょう]の価値[かち]として称賛[しょうさん]し、老[お]いを単[たん]なる「衰[おとろ]え」や「喪失[そうしつ]」としてネガティブに捉[とら]えがちである。しかし、年齢[ねんれい]を重[かさ]ねることは身体機能[しんたいきのう]の低下[ていか]を伴[ともな]う一方[いっぽう]で、長年[ながねん]の経験[けいけん]に裏打[うらう]ちされた洞察力[どうさつりょく]や、利害[りがい]を超[こ]えて物事[ものごと]を俯瞰[ふかん]する穏[おだ]やかな視座[しざ]を培[つちか]う過程[かてい]でもある。老[お]いを排除[はいじょ]すべき欠損[けっそん]ではなく人生[じんせい]の成熟期[せいじゅくき]として肯定的[こうていてき]に位置[いち]づけるとき、世代[せだい]を超[こ]えた豊[ゆた]かな循環[じゅんかん]が生[う]まれ、誰[だれ]もが安心[あんしん]して年[とし]を重[かさ]ねられる社会[しゃかい]へと近[ちか]づくに違[ちが]いない。",
        "translationVi": "Xã hội hiện đại hay ca tụng tuổi trẻ và năng suất cao như giá trị tối thượng, rồi nhìn tuổi già như sự 'suy tàn' hay 'mất mát'. Tuy nhiên tuổi tác đi kèm giảm sút thể chất nhưng cũng bồi đắp khả năng thấu thị đúc kết từ kinh nghiệm và góc nhìn điềm tĩnh bao quát vượt trên lợi ích nhất thời. Nhìn nhận tuổi già như giai đoạn chín muồi tích cực sẽ tạo nên vòng tuần hoàn phong phú giữa các thế hệ.",
        "keyVocab": ["至上", "喪失", "洞察力", "俯瞰"],
        "questions": [
            {
                "questionJp": "筆者が挙げる「年齢を重ねることで培われるもの」は何か。",
                "questionVi": "Điều gì được bồi đắp khi tuổi tác tăng lên?",
                "options": ["身体機能の向上", "洞察力や物事を俯瞰する穏やかな視座", "若者と同じ体力", "短期的な利益追求"],
                "correctIndex": 1,
                "explanationVi": "Câu hai đối lập giảm sút thể chất với chiều sâu thấu thị và góc nhìn bao quát."
            },
            {
                "questionJp": "老いを「成熟期」と位置づけることで期待される社会はどれか。",
                "questionVi": "Nhìn nhận tuổi già là 'thời kỳ chín muồi' giúp hướng tới xã hội nào?",
                "options": ["世代間が分断された社会", "誰もが安心して年を重ねられる社会", "生産性だけを求める社会", "経験が軽視される社会"],
                "correctIndex": 1,
                "explanationVi": "Câu cuối mô tả xã hội nơi ai cũng an tâm già đi trong vòng tuần hoàn thế hệ."
            }
        ]
    },
]


def nfc_deep(obj):
    if isinstance(obj, str):
        return unicodedata.normalize("NFC", obj)
    if isinstance(obj, dict):
        return {nfc_deep(k): nfc_deep(v) for k, v in obj.items()}
    if isinstance(obj, list):
        return [nfc_deep(v) for v in obj]
    return obj


def count_nfd_strings(obj) -> int:
    count = 0

    def walk(x) -> None:
        nonlocal count
        if isinstance(x, str):
            if x != unicodedata.normalize("NFC", x):
                count += 1
        elif isinstance(x, dict):
            for k, v in x.items():
                walk(k)
                walk(v)
        elif isinstance(x, list):
            for v in x:
                walk(v)

    walk(obj)
    return count


def verify_pack() -> int:
    assert OUT_PATH.exists(), f"Missing {OUT_PATH}"
    size_kb = OUT_PATH.stat().st_size / 1024.0
    data = json.loads(gzip.decompress(OUT_PATH.read_bytes()).decode("utf-8"))
    nfd_count = count_nfd_strings(data)
    assert nfd_count == 0, f"Found {nfd_count} NFD strings in reading pack"
    assert len(data) == 50, f"Expected exactly 50 passages, got {len(data)}"

    counts: dict[str, int] = {}
    seen_ids: set[str] = set()
    total_q = 0
    for p in data:
        pid = (p.get("id") or "").strip()
        assert pid and pid not in seen_ids, f"Invalid/duplicate reading id: {pid}"
        seen_ids.add(pid)
        lvl = p.get("level", "")
        assert lvl in EXPECTED_LEVELS, f"Invalid level for {pid}: {lvl}"
        counts[lvl] = counts.get(lvl, 0) + 1
        for field in ("titleJp", "titleVi", "passageJp", "passageFurigana", "translationVi"):
            assert (p.get(field) or "").strip(), f"Empty {field} in {pid}"
        kv = p.get("keyVocab")
        assert isinstance(kv, list) and len(kv) >= 2 and all(isinstance(w, str) and w.strip() for w in kv), (
            f"Invalid keyVocab in {pid}: {kv}"
        )
        qs = p.get("questions")
        assert isinstance(qs, list) and 2 <= len(qs) <= 3, f"Expected 2-3 questions in {pid}, got {len(qs) if qs else 0}"
        for qi, q in enumerate(qs):
            for qf in ("questionJp", "questionVi", "explanationVi"):
                assert (q.get(qf) or "").strip(), f"Empty {qf} in {pid}[q{qi}]"
            opts = q.get("options")
            assert isinstance(opts, list) and len(opts) == 4, f"Expected 4 options in {pid}[q{qi}]"
            cleaned = [o.strip() for o in opts if isinstance(o, str) and o.strip()]
            assert len(cleaned) == 4 and len(set(cleaned)) == 4, f"Duplicate/empty options in {pid}[q{qi}]: {opts}"
            ci = q.get("correctIndex")
            assert isinstance(ci, int) and 0 <= ci < 4, f"Invalid correctIndex in {pid}[q{qi}]: {ci}"
            total_q += 1

    for lvl in EXPECTED_LEVELS:
        assert counts.get(lvl, 0) == 10, f"Expected 10 passages for {lvl}, got {counts}"
    assert total_q >= 110, f"Expected >= 110 questions, got {total_q}"
    assert size_kb <= 200.0, f"Reading pack too big: {size_kb:.1f} KB"

    print(f"[VERIFY] reading_n5_n1.json.gz: {len(data)} passages, {total_q} questions ({size_kb:.1f} KB) -> {counts}")
    print("[OK] Offline Vietnamese JLPT N5-N1 Dokkai reading pack verified!")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Build KotoJP offline Vietnamese JLPT Dokkai reading pack")
    parser.add_argument("--verify", action="store_true", help="Only verify existing pack")
    args = parser.parse_args()
    if args.verify:
        return verify_pack()
    DATA_DIR.mkdir(parents=True, exist_ok=True)
    # Fix small typo in furigana if any before writing
    entries = nfc_deep(PASSAGES)
    raw = json.dumps(entries, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    OUT_PATH.write_bytes(gzip.compress(raw, compresslevel=9, mtime=0))
    return verify_pack()


if __name__ == "__main__":
    raise SystemExit(main())
