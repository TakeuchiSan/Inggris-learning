use serde::Serialize;
use serde_json::json;

#[derive(Serialize, Clone)]
pub struct TocItem {
    pub id: usize,
    pub part: &'static str,
    pub number_label: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub level: &'static str,
    pub read_minutes: u8,
}

#[derive(Serialize, Clone)]
pub struct FormulaBox {
    pub label: &'static str,
    pub formula: &'static str,
    pub note: &'static str,
}

#[derive(Serialize, Clone)]
pub struct SectionBlock {
    pub heading: &'static str,
    pub paragraphs: Vec<&'static str>,
    pub bullets: Vec<&'static str>,
    pub formulas: Vec<FormulaBox>,
}

#[derive(Serialize, Clone)]
pub struct TableBlock {
    pub title: &'static str,
    pub headers: Vec<&'static str>,
    pub rows: Vec<Vec<&'static str>>,
}

#[derive(Serialize, Clone)]
pub struct ExampleSentence {
    pub en: &'static str,
    pub phonetic: &'static str,
    pub id: &'static str,
    pub context: &'static str,
}

#[derive(Serialize, Clone)]
pub struct DialogueLine {
    pub speaker: &'static str,
    pub en: &'static str,
    pub id: &'static str,
}

#[derive(Serialize, Clone)]
pub struct DialogueBlock {
    pub scenario: &'static str,
    pub lines: Vec<DialogueLine>,
}

#[derive(Serialize, Clone)]
pub struct MistakeItem {
    pub wrong: &'static str,
    pub right: &'static str,
    pub reason: &'static str,
}

#[derive(Serialize, Clone)]
pub struct QuizItem {
    pub question: &'static str,
    pub options: Vec<&'static str>,
    pub answer_index: usize,
    pub explanation: &'static str,
}

#[derive(Serialize, Clone)]
pub struct Chapter {
    pub id: usize,
    pub part: &'static str,
    pub number_label: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub level: &'static str,
    pub read_minutes: u8,
    pub core_analogy: &'static str,
    pub sections: Vec<SectionBlock>,
    pub tables: Vec<TableBlock>,
    pub examples: Vec<ExampleSentence>,
    pub dialogue: DialogueBlock,
    pub mistakes: Vec<MistakeItem>,
    pub quiz: Vec<QuizItem>,
}

#[derive(Serialize)]
pub struct SearchHit {
    pub chapter_id: usize,
    pub number_label: &'static str,
    pub chapter_title: &'static str,
    pub match_type: &'static str,
    pub snippet: String,
}

pub fn url_decode(input: &str) -> String {
    let mut bytes = Vec::with_capacity(input.len());
    let raw = input.as_bytes();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'+' {
            bytes.push(b' ');
            i += 1;
        } else if raw[i] == b'%' && i + 2 < raw.len() {
            let hex = &input[i + 1..i + 3];
            if let Ok(val) = u8::from_str_radix(hex, 16) {
                bytes.push(val);
                i += 3;
            } else {
                bytes.push(raw[i]);
                i += 1;
            }
        } else {
            bytes.push(raw[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn get_query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        let mut parts = pair.splitn(2, '=');
        let k = parts.next().unwrap_or("");
        let v = parts.next().unwrap_or("");
        if k == key {
            return Some(url_decode(v));
        }
    }
    None
}

pub fn route_api(path: &str, query: Option<&str>) -> (u16, String) {
    let q = query.unwrap_or("");
    let action = get_query_param(q, "action").unwrap_or_default();

    let books = build_book();

    if action == "toc" || path.ends_with("/toc") {
        let toc: Vec<TocItem> = books
            .iter()
            .map(|c| TocItem {
                id: c.id,
                part: c.part,
                number_label: c.number_label,
                title: c.title,
                subtitle: c.subtitle,
                level: c.level,
                read_minutes: c.read_minutes,
            })
            .collect();

        let payload = json!({
            "book_title": "Mastering English: Panduan Lengkap 50 Bab dari Nol hingga Percakapan Nyata",
            "edition": "Edisi Komprehensif 50 Bab • Human-Natural Curriculum",
            "total_chapters": books.len(),
            "chapters": toc
        });
        return (200, payload.to_string());
    }

    if action == "chapter" || path.ends_with("/chapter") {
        let id: usize = get_query_param(q, "id")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);

        if let Some(ch) = books.iter().find(|c| c.id == id) {
            let payload = json!({
                "total_chapters": books.len(),
                "chapter": ch
            });
            return (200, payload.to_string());
        } else {
            return (
                404,
                json!({ "error": "Bab tidak ditemukan" }).to_string(),
            );
        }
    }

    if action == "search" || path.ends_with("/search") {
        let keyword = get_query_param(q, "q").unwrap_or_default().trim().to_lowercase();
        if keyword.len() < 2 {
            return (
                200,
                json!({ "query": keyword, "count": 0, "results": [] }).to_string(),
            );
        }

        let mut hits: Vec<SearchHit> = Vec::new();
        for ch in &books {
            if ch.title.to_lowercase().contains(&keyword)
                || ch.subtitle.to_lowercase().contains(&keyword)
                || ch.core_analogy.to_lowercase().contains(&keyword)
            {
                hits.push(SearchHit {
                    chapter_id: ch.id,
                    number_label: ch.number_label,
                    chapter_title: ch.title,
                    match_type: "Konsep Utama",
                    snippet: ch.core_analogy.chars().take(160).collect::<String>() + "...",
                });
            }

            for sec in &ch.sections {
                if sec.heading.to_lowercase().contains(&keyword) {
                    hits.push(SearchHit {
                        chapter_id: ch.id,
                        number_label: ch.number_label,
                        chapter_title: ch.title,
                        match_type: "Sub-Bab",
                        snippet: sec.heading.to_string(),
                    });
                }
                for p in &sec.paragraphs {
                    if p.to_lowercase().contains(&keyword) {
                        hits.push(SearchHit {
                            chapter_id: ch.id,
                            number_label: ch.number_label,
                            chapter_title: ch.title,
                            match_type: "Penjelasan",
                            snippet: p.chars().take(165).collect::<String>() + "...",
                        });
                        break;
                    }
                }
                for b in &sec.bullets {
                    if b.to_lowercase().contains(&keyword) {
                        hits.push(SearchHit {
                            chapter_id: ch.id,
                            number_label: ch.number_label,
                            chapter_title: ch.title,
                            match_type: "Poin Materi",
                            snippet: b.chars().take(165).collect::<String>() + "...",
                        });
                        break;
                    }
                }
            }

            for tbl in &ch.tables {
                for row in &tbl.rows {
                    let joined = row.join(" | ");
                    if joined.to_lowercase().contains(&keyword) {
                        hits.push(SearchHit {
                            chapter_id: ch.id,
                            number_label: ch.number_label,
                            chapter_title: ch.title,
                            match_type: "Tabel Referensi",
                            snippet: joined.chars().take(165).collect::<String>(),
                        });
                        break;
                    }
                }
            }

            for ex in &ch.examples {
                if ex.en.to_lowercase().contains(&keyword) || ex.id.to_lowercase().contains(&keyword) {
                    hits.push(SearchHit {
                        chapter_id: ch.id,
                        number_label: ch.number_label,
                        chapter_title: ch.title,
                        match_type: "Contoh Kalimat",
                        snippet: format!("{} — {}", ex.en, ex.id),
                    });
                }
            }

            for line in &ch.dialogue.lines {
                if line.en.to_lowercase().contains(&keyword) || line.id.to_lowercase().contains(&keyword) {
                    hits.push(SearchHit {
                        chapter_id: ch.id,
                        number_label: ch.number_label,
                        chapter_title: ch.title,
                        match_type: "Dialog",
                        snippet: format!("{}: {} ({})", line.speaker, line.en, line.id),
                    });
                    break;
                }
            }

            for m in &ch.mistakes {
                if m.wrong.to_lowercase().contains(&keyword)
                    || m.right.to_lowercase().contains(&keyword)
                    || m.reason.to_lowercase().contains(&keyword)
                {
                    hits.push(SearchHit {
                        chapter_id: ch.id,
                        number_label: ch.number_label,
                        chapter_title: ch.title,
                        match_type: "Koreksi Umum",
                        snippet: format!("❌ {} → ✅ {}", m.wrong, m.right),
                    });
                }
            }
        }

        hits.truncate(30);
        let payload = json!({
            "query": keyword,
            "count": hits.len(),
            "results": hits
        });
        return (200, payload.to_string());
    }

    (
        200,
        json!({
            "status": "online",
            "service": "Buku Bahasa Inggris Rust API (50 Bab)",
            "endpoints": [
                "/api/index?action=toc",
                "/api/index?action=chapter&id=1",
                "/api/index?action=search&q=honestly"
            ]
        })
        .to_string(),
    )
}

pub fn build_book() -> Vec<Chapter> {
    vec![
        // =====================================================================
        // BAGIAN I: KOSAKATA DASAR & FONDASI KALIMAT (BAB 01 - BAB 10)
        // =====================================================================
        Chapter {
            id: 1,
            part: "Bagian I • Kosakata Dasar & Fondasi Kalimat",
            number_label: "Bab 01",
            title: "Kata Dasar Wajib: 'Aku', Nama Benda Sehari-hari & Nama Buah Lengkap",
            subtitle: "Fondasi pertama sebelum merangkai kalimat: menguasai kata ganti orang ('aku', 'kamu', 'dia', 'mereka'), ratusan nama benda di sekitar kita, nama buah-buahan lengkap, serta makanan dan minuman.",
            level: "Pemula (Nol)",
            read_minutes: 14,
            core_analogy: "Sebelum membangun rumah mewah, kamu butuh batu bata dasarnya dulu. Di bahasa Inggris, batu bata paling penting adalah tahu cara menyebut dirimu sendiri ('I / me / my'), menunjuk benda-benda di kamar, dapur, dan tempat kerja, serta menyebut nama buah dan makanan tanpa membuka kamus.",
            sections: vec![
                SectionBlock {
                    heading: "1. Kata Dasar 'Aku / Saya' & Orang di Sekitar Kita",
                    paragraphs: vec![
                        "Dalam bahasa Indonesia, kata 'aku' atau 'saya' tetap sama mau ditaruh di depan, tengah, atau belakang kalimat ('Aku makan', 'Dia lihat aku', 'Ini HP aku'). Di bahasa Inggris, bentuk 'aku' berubah tergantung posisinya:",
                        "Gunakan 'I' (selalu huruf kapital!) saat kamu yang melakukan aksi di depan kalimat. Gunakan 'me' saat kamu menjadi sasaran di belakang kata kerja atau kata depan. Gunakan 'my' saat menempelkan kepemilikan di depan nama benda.",
                    ],
                    bullets: vec![
                        "Aku / Saya: I (pelaku) | me (sasaran) | my ... (milikku + benda) | mine (milikku berdiri sendiri).",
                        "Kamu / Kalian: you (pelaku & sasaran) | your ... (milikmu) | yours (milikmu sendiri).",
                        "Kami / Kita: we (pelaku) | us (sasaran) | our ... (milik kita) | ours (milik kita sendiri).",
                        "Mereka: they (pelaku) | them (sasaran) | their ... (milik mereka) | theirs (milik mereka sendiri).",
                        "Dia Laki-laki: he | him | his | his — Dia Perempuan: she | her | her | hers — Benda/Hewan: it | it | its.",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Pola Kepemilikan Dasar",
                            formula: "my / your / our / their / his / her + Nama Benda",
                            note: "Contoh: my phone (HP-ku), my room (kamarku), my apple (apelku), your bag (tasmu).",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Nama-Nama Benda Sehari-hari (Kamar, Gadget, Dapur & Toko)",
                    paragraphs: vec![
                        "Cara tercepat menghafal kosakata benda adalah dengan menempelkan label bahasa Inggris pada semua benda yang kamu sentuh sejak bangun tidur sampai tidur lagi. Saat menyebut satu benda tunggal yang bisa dihitung, pasang 'a' (bunyi konsonan) atau 'an' (bunyi vokal) di depannya.",
                    ],
                    bullets: vec![
                        "Kamar Tidur & Rumah: bed (kasur), pillow (bantal), blanket (selimut), bolster (guling), wardrobe (lemari pakaian), desk (meja belajar/kerja), chair (kursi), mirror (cermin), lamp (lampu), fan (kipas angin), air conditioner / AC, door (pintu), window (jendela), curtain (gorden), key (kunci), padlock (gembok), broom (sapu), trash can (tempat sampah).",
                        "Kamar Mandi: towel (handuk), soap (sabun), shampoo (sampo), toothbrush (sikat gigi), toothpaste (pasta gigi), bucket (ember), dipper (gayung), tissue (tisu), comb (sisir).",
                        "Gadget & Kerja: phone / smartphone (HP), charger (casan), cable (kabel), power bank, earphones (earphone), laptop, screen (layar), wallet (dompet), cash (uang tunai), card (kartu), receipt (struk), bag (tas), backpack (ransel), notebook (buku catatan), pen (pulpen), shelf (rak), box (kotak).",
                        "Dapur & Alat Makan: plate (piring), bowl (mangkuk), spoon (sendok), fork (garpu), knife (pisau), glass (gelas), cup / mug (cangkir), bottle (botol), stove (kompor), frying pan (wajan), rice cooker (penanak nasi), fridge (kulkas), napkin (serbet).",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Tunggal (1 Benda) vs Jamak (2+ Benda)",
                            formula: "a / an + Benda Tunggal  ↔  Angka + Benda + -s / -es",
                            note: "Contoh: one apple → two apples | one box → three boxes | one key → two keys.",
                        },
                    ],
                },
                SectionBlock {
                    heading: "3. Nama-Nama Buah Lengkap (Tropis & Internasional) + Makanan Dasar",
                    paragraphs: vec![
                        "Nama buah-buahan sering muncul dalam percakapan harian, belanja di minimarket/pasar, maupun memesan jus. Beberapa buah tropis khas Asia Tenggara punya terjemahan deskriptif yang unik dalam bahasa Inggris:",
                    ],
                    bullets: vec![
                        "Buah Populer Harian: apple (apel), banana (pisang), orange (jeruk), watermelon (semangka), melon (melon), papaya (pepaya), pineapple (nanas), grape (anggur), strawberry (stroberi), avocado (alpukat), mango (mangga), pear (pir), lemon (lemon), lime (jeruk nipis).",
                        "Buah Tropis Nusantara: dragon fruit (buah naga), guava (jambu biji), water apple / rose apple (jambu air), rambutan (rambutan), durian (durian), mangosteen (manggis), jackfruit (nangka), cempedak (cempedak), snake fruit / salak (salak), starfruit (belimbing), lychee (leci), longan (kelengkeng), soursop (sirsak), sapodilla (sawo), passion fruit (markisa), coconut (kelapa), young coconut (kelapa muda), tamarind (asam jawa), date (kurma).",
                        "Buah Beri & Impor: blueberry (bluberi), blackberry (blackberi), raspberry (rasberi), cherry (ceri), peach (persik), plum (prem), kiwi (kiwi), pomegranate (delima), fig (buah tin).",
                        "Makanan & Minuman Pokok: rice (nasi/beras), fried rice (nasi goreng), noodles (mi), bread (roti), egg (telur), chicken (ayam), beef (daging sapi), fish (ikan), cheese (keju), burger (burger), pizza (piza), vegetables (sayuran), chili (cabai), sugar (gula), salt (garam), water (air), tea (teh), coffee (kopi), milk (susu), juice (jus).",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kamus Mini 30 Buah Lengkap & Cara Bacanya",
                    headers: vec!["Bahasa Indonesia", "English", "Cara Baca Praktis", "Contoh Frasa"],
                    rows: vec![
                        vec!["Apel", "Apple", "e-pel", "a red apple (sebuah apel merah)"],
                        vec!["Pisang", "Banana", "be-na-na", "a bunch of bananas (sesisir pisang)"],
                        vec!["Jeruk", "Orange", "o-rinj", "fresh orange juice (jus jeruk segar)"],
                        vec!["Mangga", "Mango", "meng-gou", "sweet ripe mango (mangga matang manis)"],
                        vec!["Semangka", "Watermelon", "wo-ter-me-lon", "a slice of watermelon (sepotong semangka)"],
                        vec!["Pepaya", "Papaya", "pe-pai-ya", "diced papaya (pepaya potong dadu)"],
                        vec!["Nanas", "Pineapple", "pai-ne-pel", "sliced pineapple (nanas iris)"],
                        vec!["Anggur", "Grape", "greip", "seedless grapes (anggur tanpa biji)"],
                        vec!["Alpukat", "Avocado", "a-vo-ka-dou", "avocado smoothie (jus alpukat kental)"],
                        vec!["Buah Naga", "Dragon fruit", "dre-gen fruut", "red dragon fruit (buah naga merah)"],
                        vec!["Jambu Biji", "Guava", "gwa-va", "pink guava juice (jus jambu merah)"],
                        vec!["Manggis", "Mangosteen", "meng-gou-stiin", "sweet mangosteen (manggis manis)"],
                        vec!["Salak", "Snake fruit", "sneik fruut", "crunchy snake fruit (salak renyah)"],
                        vec!["Belimbing", "Starfruit", "star-fruut", "yellow starfruit (belimbing kuning)"],
                        vec!["Sirsak", "Soursop", "sau-er-sop", "soursop juice (jus sirsak)"],
                        vec!["Nangka", "Jackfruit", "jek-fruut", "ripe jackfruit (nangka matang)"],
                        vec!["Kelengkeng", "Longan", "long-gen", "fresh longan (kelengkeng segar)"],
                        vec!["Kelapa Muda", "Young coconut", "yang kou-ke-nat", "iced young coconut (es kelapa muda)"],
                    ],
                },
                TableBlock {
                    title: "Kamus Benda Sehari-hari di Sekitar Kita",
                    headers: vec!["Kategori", "English", "Arti Indonesia", "Contoh Pemakaian"],
                    rows: vec![
                        vec!["Kamar", "Pillow & Blanket", "Bantal & Selimut", "My pillow is super soft."],
                        vec!["Kamar", "Wardrobe & Mirror", "Lemari & Cermin", "Hang your jacket in the wardrobe."],
                        vec!["Gadget", "Charger & Power bank", "Casan & Power bank", "Where is my phone charger?"],
                        vec!["Toko/Kerja", "Receipt & Barcode", "Struk & Kode batang", "Here is your receipt, thank you!"],
                        vec!["Makan", "Plate, Bowl, Spoon", "Piring, Mangkuk, Sendok", "I need a spoon for my soup."],
                        vec!["Makan", "Bottle & Mug", "Botol & Cangkir", "Fill my bottle with cold water."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I always keep a bottle of water and an apple in my backpack.",
                    phonetic: "ai ol-weiz kiip e bo-tel ov wo-ter end an e-pel in mai bek-pek",
                    id: "Aku selalu nyimpan sebotol air dan sebuah apel di dalam ranselku.",
                    context: "Menggabungkan kata 'aku' (I/my), nama benda (bottle, backpack), dan buah (apple)",
                },
                ExampleSentence {
                    en: "Can you pass me the charger on the desk next to my pillow?",
                    phonetic: "ken yu pas mi dhe char-jer on dhe desk nekst tu mai pi-lou",
                    id: "Bisa tolong ambilin casan di atas meja di sebelah bantalku?",
                    context: "Menyebut benda-benda di dalam kamar secara alami",
                },
                ExampleSentence {
                    en: "My favorite fruits are mango, watermelon, and dragon fruit.",
                    phonetic: "mai fei-ve-rit fruuts ar meng-gou, wo-ter-me-lon, end dre-gen fruut",
                    id: "Buah favoritku adalah mangga, semangka, dan buah naga.",
                    context: "Menyebutkan daftar buah kesukaan",
                },
                ExampleSentence {
                    en: "She put two bananas, some milk, and ice cubes into the blender.",
                    phonetic: "shi put tu be-na-naz, sam milk, end ais kyuubz in-tu dhe blen-der",
                    id: "Dia memasukkan dua buah pisang, sedikit susu, dan es batu ke dalam blender.",
                    context: "Bentuk jamak 'two bananas' + benda dapur",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Belanja Buah & Kebutuhan Harian di Minimarket",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "Hey Haikal, what are you buying? Your basket is full of fruit!",
                        id: "Hei Haikal, kamu beli apa aja? Keranjangmu penuh sama buah!",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yeah! I'm grabbing some bananas, red apples, and a pack of cut watermelon for my room.",
                        id: "Iya! Aku ambil pisang, apel merah, sama sebungkus semangka potong buat di kamar kos.",
                    },
                    DialogueLine {
                        speaker: "Raka",
                        en: "Nice choice. Don't forget to grab a new toothbrush and tissue too—you said yours ran out.",
                        id: "Pilihan bagus. Jangan lupa ambil sikat gigi baru sama tisu juga—katanya punyamu habis.",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Oh right, thanks for reminding me! Let me grab those from aisle two real quick.",
                        id: "Oh iya bener, makasih udah ngingetin! Biar aku ambil itu di lorong dua sebentar.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Me want to buy a apple and two banana.",
                    right: "I want to buy an apple and two bananas.",
                    reason: "Pelaku di depan kalimat memakai 'I' (bukan 'Me'), 'apple' diawali bunyi vokal ('an apple'), dan 'two' wajib diikuti jamak ('bananas').",
                },
                MistakeItem {
                    wrong: "This is mine phone.",
                    right: "This is my phone. / This phone is mine.",
                    reason: "'My' ditaruh sebelum kata benda ('my phone'), sedangkan 'mine' berdiri sendiri di akhir tanpa mengulang benda.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah terjemahan yang tepat untuk 'buah naga, jambu biji, dan alpukat'?",
                    options: vec![
                        "dragon fruit, guava, and avocado",
                        "snake fruit, mango, and papaya",
                        "starfruit, lychee, and pineapple",
                        "jackfruit, guava, and coconut",
                    ],
                    answer_index: 0,
                    explanation: "Dragon fruit = buah naga, guava = jambu biji, avocado = alpukat.",
                },
                QuizItem {
                    question: "Pilih susunan kata ganti 'aku' yang benar: '___ put ___ keys on the table, please give them to ___.'",
                    options: vec![
                        "Me / my / I",
                        "I / my / me",
                        "I / mine / me",
                        "My / I / mine",
                    ],
                    answer_index: 1,
                    explanation: "Pelaku di depan memakai 'I', kepemilikan sebelum benda memakai 'my', dan sasaran setelah 'to' memakai 'me'.",
                },
            ],
        },
        Chapter {
            id: 2,
            part: "Bagian I • Kosakata Dasar & Fondasi Kalimat",
            number_label: "Bab 02",
            title: "Kata Kegiatan Harian & Variasi Ekspresi 'Jujur' dalam Obrolan",
            subtitle: "Menguasai kata kerja rutinitas sehari-hari dari bangun tidur hingga terlelap, serta cara mengatakan 'jujur', 'sebenarnya', dan 'intinya' seperti penutur asli.",
            level: "Pemula (Nol)",
            read_minutes: 13,
            core_analogy: "Jika nama benda adalah 'aktor' di atas panggung, maka kata kegiatan harian adalah 'aksi' yang mereka lakukan dari pagi sampai malam. Sementara kata seperti 'jujur' ('Honestly') adalah bumbu emosi yang membuat kalimatmu terdengar hangat seperti manusia sungguhan, bukan mesin penerjemah.",
            sections: vec![
                SectionBlock {
                    heading: "1. Kata Kegiatan Harian Lengkap (Dari Bangun Tidur Sampai Malam)",
                    paragraphs: vec![
                        "Hafalkan kata kerja kegiatan harian ini dalam bentuk frasa utuh (kata kerja + objeknya), bukan satu kata terpisah, supaya mulutmu langsung otomatis mengucapkannya:",
                    ],
                    bullets: vec![
                        "Pagi Hari (Morning Routine): wake up (bangun membuka mata), get up (bangun beranjak dari kasur), make my bed (merapikan kasur), brush my teeth (sikat gigi), wash my face (cuci muka), take a shower (mandi), get dressed (berpakaian), comb my hair (menyisir rambut), have breakfast (sarapan), brew coffee / tea (menyeduh kopi/teh), leave home / head out (berangkat keluar rumah), commute (perjalanan berangkat kerja).",
                        "Siang & Pekerjaan (Work & Daytime): arrive at work (tiba di tempat kerja), clock in (absen masuk), check the schedule (mengecek jadwal), serve customers (melayani pelanggan), restock shelves (mengisi ulang rak), take a break (istirahat sejenak), grab lunch (makan siang cepat), pray (beribadah/salat), reply to messages (membalas pesan).",
                        "Sore & Malam (Evening & Night): clock out (absen pulang), head back home (pulang ke rumah/kos), take a nap (tidur siang singkat), do laundry (mencuci baju), sweep the floor (menyapu lantai), work out / exercise (olahraga), cook dinner (masak makan malam), order food (pesan makanan), study English (belajar bahasa Inggris), write code (ngoding), wind down / chill (bersantai melepas penat), set an alarm (menyetel alarm), go to sleep / hit the sack (tidur).",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Menceritakan Rutinitas Harian",
                            formula: "I usually + Kegiatan Harian + at [Jam] / in the morning",
                            note: "Contoh: I usually wake up at 5 AM and take a quick shower.",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Cara Mengatakan 'Jujur' & Kata Penegas Alami di Obrolan Nyata",
                    paragraphs: vec![
                        "Dalam percakapan sehari-hari di Indonesia, kita sering menyelipkan kata 'Jujur ya...', 'Sebenarnya sih...', atau 'Intinya...'. Penutur bahasa Inggris melakukan hal yang persis sama! Menguasai 7 kata pembuka ini akan langsung membuat obrolanmu terasa hidup:",
                    ],
                    bullets: vec![
                        "Honestly (Jujur / Sejujurnya): 'Honestly, I'm super hungry right now.' (Jujur, aku lapar banget sekarang.)",
                        "To be honest / TBH (Jujur aja ya): 'To be honest, I didn't understand that part at first.' (Jujur aja, awalnya aku nggak paham bagian itu.)",
                        "Not gonna lie / NGL (Nggak bohong deh / Jujur nih — sangat populer di anak muda): 'Not gonna lie, this burger tastes amazing!' (Jujur nih, burger ini enak parah!)",
                        "Truth be told (Kalau mau jujur / Terus terang): 'Truth be told, I prefer working the morning shift.'",
                        "Frankly (Terus terang — sedikit lebih tegas): 'Frankly, we need more time to finish this.'",
                        "Actually (Sebenarnya / Malah — dipakai mengoreksi halus atau menambah fakta): 'Actually, I already finished my work!' (Sebenarnya aku udah kelar kerjanya!)",
                        "Basically (Intinya / Pada dasarnya): 'Basically, you just tap here to pay.' (Intinya, kamu tinggal tap di sini buat bayar.)",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Panduan Ekspresi 'Jujur' & Nuansa Emosinya",
                    headers: vec!["Ungkapan English", "Arti Indonesia", "Nuansa & Kapan Dipakai"],
                    rows: vec![
                        vec!["Honestly, ...", "Jujur, ...", "Paling aman & alami di semua situasi (teman maupun kerja)."],
                        vec!["To be honest, ... (TBH)", "Jujur aja ya, ...", "Santai, terbuka saat mengakui pendapat atau perasaan."],
                        vec!["Not gonna lie, ... (NGL)", "Jujur nih / Nggak bohong, ...", "Kasual / akrab saat memuji atau mengeluh ringan."],
                        vec!["Actually, ...", "Sebenarnya, ...", "Meluruskan info dengan sopan (bukan 'sebenarnya' yg kaku)."],
                        vec!["Seriously, ...", "Seriusan, ...", "Menekankan bahwa kamu tidak sedang bercanda."],
                        vec!["Basically, ...", "Intinya, ...", "Menyederhanakan penjelasan panjang menjadi satu kalimat."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Honestly, I wake up at 5 AM every day, take a shower, and head straight to work.",
                    phonetic: "o-nest-li, ai weik ap et faiv ei-em ev-ri dei, teik e shau-er, end hed streit tu werk",
                    id: "Jujur, aku bangun jam 5 pagi tiap hari, mandi, terus langsung berangkat kerja.",
                    context: "Menggabungkan 'Honestly' dengan rangkaian kegiatan harian pagi hari",
                },
                ExampleSentence {
                    en: "To be honest, I'm too tired to cook dinner tonight, so I'm just gonna order food.",
                    phonetic: "tu bi o-nest, aim tu tai-erd tu kuk di-ner tu-nait, so aim jast go-na or-der fuud",
                    id: "Jujur aja, aku terlalu capek buat masak makan malam ini, jadi aku mau pesan makan aja.",
                    context: "Memakai 'To be honest' dan kegiatan malam ('cook dinner', 'order food')",
                },
                ExampleSentence {
                    en: "Not gonna lie, studying English for 15 minutes before bed really helps!",
                    phonetic: "not go-na lai, sta-di-ing ing-glish for fif-tiin mi-nits bi-for bed ri-li helps",
                    id: "Jujur nih, belajar bahasa Inggris 15 menit sebelum tidur beneran ngebantu banget!",
                    context: "'Not gonna lie' untuk testimoni jujur yang kasual",
                },
                ExampleSentence {
                    en: "After I clock out, I usually head back to my room, take a nap, and reply to messages.",
                    phonetic: "af-ter ai klok aut, ai yu-zhu-a-li hed bek tu mai ruum, teik e nep, end ri-plai tu me-si-jiz",
                    id: "Setelah aku absen pulang kerja, aku biasanya balik ke kamar, tidur siang sebentar, lalu balas pesan.",
                    context: "Urutan kegiatan sore hari yang sangat natural",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Ngobrol Santai Tentang Rutinitas Harian & Jujur Soal Rasa Capek",
                lines: vec![
                    DialogueLine {
                        speaker: "Bima",
                        en: "Hey Haikal, what does your daily routine usually look like on weekdays?",
                        id: "Hei Haikal, rutinitas harianmu pas hari kerja biasanya kayak gimana?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Honestly, it's pretty packed! I wake up early, brush my teeth, take a quick shower, and clock in before six.",
                        id: "Jujur, padat banget! Aku bangun pagi, sikat gigi, mandi cepat, dan absen masuk sebelum jam enam.",
                    },
                    DialogueLine {
                        speaker: "Bima",
                        en: "Whoa, that's super early. What do you do after you finish your shift?",
                        id: "Wah, pagi banget tuh. Kamu ngapain setelah kelar shift?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "To be honest, the first thing I do is grab lunch and take a one-hour nap. After that, I wind down and practice English or code.",
                        id: "Jujur aja, hal pertama yang aku lakuin adalah makan siang terus tidur siang sejam. Habis itu aku santai dan latihan bahasa Inggris atau ngoding.",
                    },
                    DialogueLine {
                        speaker: "Bima",
                        en: "Not gonna lie, I respect your discipline, man! I usually just scroll on my phone until midnight.",
                        id: "Jujur nih, aku salut sama disiplinmu, bro! Aku biasanya cuma scroll HP sampai tengah malam.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Honest, I am very sleepy today.",
                    right: "Honestly, I'm really sleepy today.",
                    reason: "Sebagai kata pembuka kalimat ('Jujur, ...'), gunakan bentuk adverb 'Honestly', bukan adjective 'Honest'.",
                },
                MistakeItem {
                    wrong: "I always take a bath every morning. (padahal pakai gayung/shower)",
                    right: "I always take a shower every morning.",
                    reason: "'Take a bath' berarti berendam di bak mandi (bathtub); untuk mandi harian dengan shower/gayung, penutur asli memakai 'take a shower'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah kata yang paling tepat untuk memulai kalimat dengan arti 'Jujur, aku belum makan siang'?",
                    options: vec![
                        "Honest, I haven't eaten lunch yet.",
                        "Honestly, I haven't eaten lunch yet.",
                        "Honesty, I haven't eaten lunch yet.",
                        "Actually honest, I haven't eaten lunch.",
                    ],
                    answer_index: 1,
                    explanation: "'Honestly,' di awal kalimat adalah padanan paling alami untuk 'Jujur,...'.",
                },
                QuizItem {
                    question: "Apa arti frasa kegiatan harian 'clock in' dan 'clock out'?",
                    options: vec![
                        "Memperbaiki jam dinding dan membeli jam baru.",
                        "Absen masuk kerja dan absen pulang kerja.",
                        "Menyetel alarm pagi dan mematikan alarm.",
                        "Mulai tidur dan bangun tidur.",
                    ],
                    answer_index: 1,
                    explanation: "'Clock in' = mencatat jam masuk kerja; 'clock out' = mencatat jam pulang kerja.",
                },
            ],
        },
        Chapter {
            id: 3,
            part: "Bagian I • Kosakata Dasar & Fondasi Kalimat",
            number_label: "Bab 03",
            title: "Kata Sifat Dasar, Warna, Ukuran & Ekspresi Perasaan Harian",
            subtitle: "Mendeskripsikan wujud benda, rasa makanan, cuaca, serta perasaanmu ('lapar', 'ngantuk', 'semangat', 'gugup') tanpa terjemahan kaku.",
            level: "Pemula (Nol)",
            read_minutes: 10,
            core_analogy: "Kata sifat (Adjectives) adalah pewarna gambar. Tanpa kata sifat, kamu cuma bisa bilang 'I ate a burger'; dengan kata sifat, pendengar langsung bisa membayangkan 'I ate a huge, juicy, hot burger!'",
            sections: vec![
                SectionBlock {
                    heading: "1. Pasangan Kata Sifat Sehari-hari yang Paling Sering Dipakai",
                    paragraphs: vec![
                        "Ingat aturan emas posisi kata sifat di bahasa Inggris: kata sifat selalu ditaruh DI DEPAN kata benda ('a cold drink', bukan 'a drink cold'), atau di belakang 'am / is / are' ('The drink is cold').",
                    ],
                    bullets: vec![
                        "Ukuran & Berat: big / huge (besar / besar banget) ↔ small / tiny (kecil / mungil) | heavy (berat) ↔ light (ringan) | long (panjang) ↔ short (pendek).",
                        "Harga & Kualitas: cheap / affordable (murah / terjangkau) ↔ expensive / pricey (mahal) | good / awesome (bagus / keren) ↔ bad / terrible (buruk / parah).",
                        "Suasana & Kecepatan: crowded / packed (ramai / penuh sesak) ↔ quiet / empty (sepi / kosong) | fast / quick (cepat) ↔ slow (lambat) | clean (bersih) ↔ messy / dirty (berantakan / kotor).",
                        "Rasa Makanan: delicious / tasty (enak) ↔ bland (hambar) | spicy (pedas) | sweet (manis) | salty (asin) | sour (asam) | bitter (pahit) | crispy / crunchy (renyah).",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Mengekspresikan Perasaan & Kondisi Tubuh Secara Natural",
                    paragraphs: vec![
                        "Gunakan ungkapan manusiawi ini untuk menjawab pertanyaan 'How are you?' selain jawaban membosankan 'I am fine':",
                    ],
                    bullets: vec![
                        "Lapar & Haus: hungry (lapar) → starving (kelaparan banget) | full / stuffed (kenyang banget) | thirsty (haus).",
                        "Energi & Kantuk: sleepy (ngantuk) | tired (capek) → exhausted / drained (lelah luar biasa) | energized / refreshed (segar kembali).",
                        "Emosi: happy / excited (senang / bersemangat) | nervous (gugup) | confused (bingung) | relieved (lega) | stressed out (stres/tertekan).",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Upgrade Kata Sifat Biasa ke Versi Lebih Ekspresif",
                    headers: vec!["Kata Biasa", "Versi Lebih Hidup", "Arti Alami"],
                    rows: vec![
                        vec!["very hungry", "starving", "kelaparan banget"],
                        vec!["very tired", "exhausted / beat", "capek banget"],
                        vec!["very big", "huge / massive", "gede banget"],
                        vec!["very small", "tiny", "kecil mungil"],
                        vec!["very crowded", "packed", "penuh sesak"],
                        vec!["very good", "awesome / solid", "keren / mantap"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I'm starving! Let's get a huge spicy chicken burger and an iced tea.",
                    phonetic: "aim star-ving! lets get e hyuuj spai-si chi-ken ber-ger end an aist ti",
                    id: "Aku kelaparan banget! Ayo beli burger ayam pedas ukuran jumbo sama es teh.",
                    context: "Urutan kata sifat sebelum kata benda: ukuran (huge) + rasa (spicy) + benda",
                },
                ExampleSentence {
                    en: "My room is a bit messy right now, so I'm gonna clean it up before sleeping.",
                    phonetic: "mai ruum iz e bit me-si rait nau, so aim go-na kliin it ap bi-for slii-ping",
                    id: "Kamarku agak berantakan sekarang, jadi bakal aku beresin sebelum tidur.",
                    context: "'A bit messy' = agak berantakan",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mencicipi Makanan Baru & Membahas Suasana Tempat",
                lines: vec![
                    DialogueLine {
                        speaker: "Rizal",
                        en: "How's the new pizza place? Is it pricey?",
                        id: "Gimana tempat piza barunya? Mahal nggak?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Not at all! It's super affordable, the crust is crispy, and the cheese is rich and savory.",
                        id: "Nggak sama sekali! Terjangkau banget, pinggirannya renyah, dan kejunya gurih melimpah.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I bought a phone new yesterday.",
                    right: "I bought a new phone yesterday.",
                    reason: "Kata sifat ('new') selalu diletakkan di depan kata benda ('phone'), kebalikan dari pola bahasa Indonesia.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah padanan kata sifat yang paling alami untuk menggambarkan restoran yang penuh sesak pengunjung?",
                    options: vec!["The restaurant is packed.", "The restaurant is bland.", "The restaurant is tiny.", "The restaurant is sour."],
                    answer_index: 0,
                    explanation: "'Packed' adalah kata sifat percakapan sehari-hari untuk tempat yang penuh sesak.",
                },
            ],
        },
        Chapter {
            id: 4,
            part: "Bagian I • Kosakata Dasar & Fondasi Kalimat",
            number_label: "Bab 04",
            title: "Angka, Harga Rupiah, Jam, Hari & Tanggal dalam Transaksi Nyata",
            subtitle: "Cara menyebut nominal harga puluhan hingga jutaan, membaca jam seperti penutur asli, serta menyebut hari dan tanggal tanpa ragu.",
            level: "Pemula (Nol)",
            read_minutes: 10,
            core_analogy: "Dalam transaksi nyata, angka adalah bahasa universal. Kunci menyebut nominal Rupiah dalam bahasa Inggris adalah memecahnya per tiga nol: 'thousand' (ribu) dan 'million' (juta).",
            sections: vec![
                SectionBlock {
                    heading: "1. Menyebut Nominal Harga, Diskon & Persentase",
                    paragraphs: vec![
                        "Jangan bingung saat harus menyebutkan harga barang kepada turis atau membaca angka keuangan:",
                    ],
                    bullets: vec![
                        "Belasan vs Puluhan (Perhatikan tekanan suara!): 13 thirteen vs 30 thirty | 14 fourteen vs 40 forty | 15 fifteen vs 50 fifty.",
                        "Ratusan & Ribuan: 500 = five hundred | 15.000 = fifteen thousand | 45.500 = forty-five thousand five hundred.",
                        "Jutaan: 1.000.000 = one million | 2.500.000 = two point five million / two million five hundred thousand.",
                        "Persen & Desimal: 10% = ten percent | 2.5 = two point five (titik dibaca 'point').",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Membaca Jam, Hari & Tanggal Secara Praktis",
                    paragraphs: vec![
                        "Dalam obrolan modern, menyebut jam secara digital ('six thirty' untuk 06:30) jauh lebih praktis dan sama benarnya dengan gaya klasik ('half past six'):",
                    ],
                    bullets: vec![
                        "Tepat waktu: 06:00 AM = six o'clock in the morning / six AM sharp.",
                        "Menit 01–09 (pakai 'oh'): 07:05 = seven oh five.",
                        "Menit 10–59 (langsung sebut angkanya): 08:15 = eight fifteen | 09:45 = nine forty-five.",
                        "Hari: Monday, Tuesday, Wednesday (dibaca: wenz-dei), Thursday, Friday, Saturday, Sunday.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Konversi Cepat Nominal Rupiah & Jam Harian",
                    headers: vec!["Angka / Waktu", "Cara Ucap English", "Contoh Kalimat"],
                    rows: vec![
                        vec!["Rp 25.000", "twenty-five thousand rupiah", "The total is twenty-five thousand rupiah."],
                        vec!["Rp 150.000", "one hundred fifty thousand", "I spent one hundred fifty thousand on groceries."],
                        vec!["06:05 AM", "six oh five AM", "My shift starts at six oh five AM."],
                        vec!["07:30 PM", "seven thirty PM", "Let's meet at seven thirty PM."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Your total comes to fifty-two thousand rupiah, and your change is eight thousand.",
                    phonetic: "yor tou-tel kamz tu fif-ti tu thau-zend ru-pi-ya, end yor cheinj iz eit thau-zend",
                    id: "Total belanja Anda lima puluh dua ribu rupiah, dan kembaliannya delapan ribu.",
                    context: "Transaksi kasir yang jelas dan sopan",
                },
                ExampleSentence {
                    en: "Today is Tuesday, December eighth, and our promo ends on Sunday.",
                    phonetic: "tu-dei iz tyuuz-dei, di-sem-ber eith, end au-er pro-mo endz on san-dei",
                    id: "Hari ini Selasa, tanggal delapan Desember, dan promo kami berakhir hari Minggu.",
                    context: "Menyebut hari dan tanggal dengan ordinal number ('eighth')",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Menanyakan Harga & Jam Tutup Toko",
                lines: vec![
                    DialogueLine {
                        speaker: "Customer",
                        en: "Excuse me, how much is this pack of coffee, and what time do you guys close?",
                        id: "Permisi, berapa harga sebungkus kopi ini, dan kalian tutup jam berapa?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "That one is thirty-eight thousand rupiah, and we're open until eleven PM tonight.",
                        id: "Yang itu tiga puluh delapan ribu rupiah, dan kami buka sampai jam sebelas malam ini.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "The price is fifty thousands rupiah.",
                    right: "The price is fifty thousand rupiah.",
                    reason: "Kata 'hundred', 'thousand', dan 'million' tidak memakai '-s' saat didahului angka spesifik.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Bagaimana cara membaca jam '08:05' dengan gaya percakapan modern?",
                    options: vec!["eight oh five", "eight zero five o'clock", "five after eight sharp", "eight fifty"],
                    answer_index: 0,
                    explanation: "Angka nol di tengah jam dibaca 'oh', sehingga 08:05 menjadi 'eight oh five'.",
                },
            ],
        },
        Chapter {
            id: 5,
            part: "Bagian I • Kosakata Dasar & Fondasi Kalimat",
            number_label: "Bab 05",
            title: "Cara Kerja Kalimat & Rahasia To Be (am, is, are) + Contractions",
            subtitle: "Membedakan kalimat aksi vs kalimat kondisi serta menggunakan singkatan alami agar tidak terdengar kaku seperti robot.",
            level: "Dasar",
            read_minutes: 11,
            core_analogy: "Setiap kalimat bahasa Inggris wajib punya mesin penggerak: jika ada aktivitas fisik/mental (makan, kerja, beli), pakai Verb langsung; jika cuma menjelaskan sifat, perasaan, profesi, atau lokasi, pasang jembatan TO BE (am, is, are).",
            sections: vec![
                SectionBlock {
                    heading: "1. Dua Jalur Besar Kalimat: Aksi (Verbal) vs Kondisi (Nominal)",
                    paragraphs: vec![
                        "Jangan pernah menggabungkan To Be (am/is/are) dengan Verb 1 murni! Kalimat 'I am agree' atau 'She is work' salah kaprah karena mesinnya ganda.",
                    ],
                    bullets: vec![
                        "Jalur Verbal (Ada Aksi): Subjek + Verb 1 → 'I agree with you', 'They sell fresh burgers'.",
                        "Jalur Nominal (Sifat / Lokasi / Profesi): Subjek + am/is/are + Kata Sifat/Tempat → 'I am ready', 'The store is open'.",
                        "Pasangan Emas: I + am | He/She/It + is | You/We/They + are.",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Jalur Kondisi / Sifat / Lokasi",
                            formula: "Subject + am / is / are + Adjective / Noun / Place",
                            note: "Contoh: The burger is hot. / We are at the counter.",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Contractions: Peleburan Alami Manusia",
                    paragraphs: vec![
                        "Dalam obrolan nyata, penutur asli selalu menyambung subjek dan kata bantu agar ritme bicaranya mengalir mulus:",
                    ],
                    bullets: vec![
                        "I am → I'm | You are → You're | We are → We're | They are → They're.",
                        "He is → He's | She is → She's | It is → It's (bedakan dengan 'its' tanpa apostrof untuk kepemilikan benda).",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Perbandingan Versi Buku Teks vs Versi Manusia Nyata",
                    headers: vec!["Kaku (Buku Teks)", "Alami (Percakapan)", "Arti"],
                    rows: vec![
                        vec!["I am very tired today.", "I'm exhausted today.", "Aku capek banget hari ini."],
                        vec!["It is not a big problem.", "It's no big deal.", "Nggak masalah besar kok."],
                        vec!["They are not ready yet.", "They aren't ready yet.", "Mereka belum siap."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I'm ready for the morning shift, and the coffee is already brewed.",
                    phonetic: "aim re-di for dhe mor-ning shift, end dhe ko-fi iz ol-re-di bruud",
                    id: "Aku udah siap buat shift pagi, dan kopinya udah diseduh.",
                    context: "Memakai kontraksi 'I'm' dan To Be 'is' untuk keadaan",
                },
                ExampleSentence {
                    en: "She works at the front counter, and she's super friendly to customers.",
                    phonetic: "shi werks et dhe frant kaun-ter, end shiiz su-per frend-li tu kas-to-merz",
                    id: "Dia kerja di meja kasir depan, dan dia ramah banget sama pelanggan.",
                    context: "Menggabungkan Jalur Verbal ('works') dan Jalur Nominal ('she's super friendly')",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengecek Kesiapan Sebelum Toko Buka",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "Hey, are we good to open the front door now?",
                        id: "Hei, kita udah siap buka pintu depan sekarang?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Almost! The register is online, and I'm just turning on the lights now.",
                        id: "Hampir! Mesin kasirnya udah online, dan aku tinggal nyalain lampu sekarang.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I am agree with your plan.",
                    right: "I agree with your plan.",
                    reason: "'Agree' adalah kata kerja (Verb), jadi tidak boleh didahului 'am'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah kalimat yang benar secara tata bahasa?",
                    options: vec!["She is work in Semarang.", "She works in Semarang.", "She working in Semarang.", "She are work in Semarang."],
                    answer_index: 1,
                    explanation: "Untuk fakta/rutinitas dengan kata kerja 'work', gunakan Jalur Verbal langsung: 'She works'.",
                },
            ],
        },
        Chapter {
            id: 6,
            part: "Bagian I • Kosakata Dasar & Fondasi Kalimat",
            number_label: "Bab 06",
            title: "Membentuk Kalimat Negatif & Pertanyaan Yes/No Tanpa Gugup",
            subtitle: "Memahami tugas 'don't, doesn't, didn't' serta cara membalik kata bantu di depan subjek untuk bertanya cepat.",
            level: "Dasar",
            read_minutes: 10,
            core_analogy: "Kata kerja biasa (seperti 'eat', 'like', 'know') tidak kuat mengangkat kata 'not' sendirian. Karena itu mereka memanggil asisten bernama DO / DOES / DID untuk menopang 'not' ('don't know') atau melompat ke depan saat bertanya ('Do you know?').",
            sections: vec![
                SectionBlock {
                    heading: "1. Aturan Asisten DO, DOES, dan DID",
                    paragraphs: vec![
                        "Begitu asisten 'does' atau 'did' muncul di dalam kalimat, kata kerja utamanya langsung kembali ke bentuk dasar murni (Verb 1 tanpa -s dan tanpa -ed):",
                    ],
                    bullets: vec![
                        "Sekarang (I/You/We/They): 'I don't mind' | 'Do you have change?'",
                        "Sekarang (He/She/It): 'It doesn't work' (bukan 'doesn't works') | 'Does this come with fries?'",
                        "Masa Lampau (Semua Subjek): 'I didn't see your text' (bukan 'didn't saw') | 'Did you clock out yet?'",
                        "Kalimat To Be (Tidak perlu do/does): 'I'm not busy' | 'Are you hungry?' | 'Was it expensive?'",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Pola Tanya Yes/No Verbal",
                            formula: "Do / Does / Did + Subject + Verb 1 Murni ?",
                            note: "Contoh: Did you save the file? / Does he speak English?",
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Matriks Kalimat Negatif & Tanya",
                    headers: vec!["Waktu & Subjek", "Negatif", "Pertanyaan Yes/No"],
                    rows: vec![
                        vec!["Present (I/You/We/They)", "I don't understand.", "Do you understand?"],
                        vec!["Present (He/She/It)", "He doesn't live here.", "Does he live here?"],
                        vec!["Past (Semua subjek)", "We didn't order dessert.", "Did you order dessert?"],
                        vec!["To Be (Sifat/Lokasi)", "She isn't tired.", "Is she tired?"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I didn't catch what you just said—could you repeat that?",
                    phonetic: "ai di-dent kech wat yu jast sed—kud yu ri-piit dhat",
                    id: "Aku nggak nangkep apa yang barusan kamu bilang—bisa diulang?",
                    context: "'Didn't' diikuti Verb 1 murni 'catch'",
                },
                ExampleSentence {
                    en: "Does this burger come with melted mozzarella cheese?",
                    phonetic: "daz dhis ber-ger kam with mel-ted mot-sa-re-la chiiz",
                    id: "Apakah burger ini sudah termasuk keju mozzarella lumer?",
                    context: "Pertanyaan di restoran memakai 'Does + benda tunggal + Verb 1'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengecek Pesanan & Konfirmasi",
                lines: vec![
                    DialogueLine {
                        speaker: "Dina",
                        en: "Did you already send the promo recap to the group?",
                        id: "Kamu udah ngirim rekap promonya ke grup belum?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Not yet! I didn't finish the last column because the system was lagging.",
                        id: "Belum! Aku belum beresin kolom terakhir soalnya sistemnya tadi lemot.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "She didn't went to the store yesterday.",
                    right: "She didn't go to the store yesterday.",
                    reason: "Setelah 'didn't', kata kerja wajib kembali ke Verb 1 ('go').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih pertanyaan yang benar untuk menanyakan 'Apakah dia (laki-laki) suka kopi?'",
                    options: vec!["Does he likes coffee?", "Does he like coffee?", "Do he like coffee?", "Is he like coffee?"],
                    answer_index: 1,
                    explanation: "Setelah 'Does', kata kerja 'like' kembali ke bentuk dasar tanpa '-s'.",
                },
            ],
        },
        Chapter {
            id: 7,
            part: "Bagian I • Kosakata Dasar & Fondasi Kalimat",
            number_label: "Bab 07",
            title: "Seni Bertanya (5W + 1H), Why vs Because & How Come",
            subtitle: "Menggali cerita dengan pertanyaan terbuka, membedakan 'because' vs 'because of', serta memakai gaya santai 'How come?'.",
            level: "Dasar",
            read_minutes: 11,
            core_analogy: "Jika pertanyaan Yes/No menutup pintu obrolan dalam satu detik, pertanyaan 5W+1H membuka pintu cerita lebar-lebar. Sementara 'Because' butuh kalimat penuh, dan 'Because of' langsung menunjuk penyebab berupa benda.",
            sections: vec![
                SectionBlock {
                    heading: "1. Why, Because, Because of & How Come",
                    paragraphs: vec![
                        "Gunakan empat jembatan logika ini untuk bertanya dan menjawab alasan secara manusiawi:",
                    ],
                    bullets: vec![
                        "Why + kata bantu + S + V? → 'Why did you stay up late?'",
                        "How come + S + V? (Santai, urutan tidak dibalik!) → 'How come you're still awake?' (Kok kamu masih melek?).",
                        "Because + Kalimat (S + V) → 'Because I was fixing a bug.'",
                        "Because of + Kata Benda → 'I was late because of heavy traffic.'",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Perbedaan Because vs Because of",
                            formula: "because + [Subject + Verb]  |  because of + [Noun / Frasa Benda]",
                            note: "Contoh: because it rained (kalimat) vs because of the rain (benda).",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Variasi 'How' untuk Mengukur Waktu, Harga & Jarak",
                    paragraphs: vec![
                        "Gabungkan 'How' dengan kata sifat untuk bertanya secara presisi:",
                    ],
                    bullets: vec![
                        "How much (harga / tak terhitung) | How many (jumlah benda terhitung).",
                        "How long (berapa lama durasinya) | How far (seberapa jauh jaraknya) | How often (seberapa sering).",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Alat Pancing Cerita 5W + 1H",
                    headers: vec!["Kata Tanya", "Fungsi", "Contoh Percakapan"],
                    rows: vec![
                        vec!["What", "Menanyakan hal/aktivitas", "What are you working on tonight?"],
                        vec!["Where", "Menanyakan lokasi", "Where did you buy that burger?"],
                        vec!["When", "Menanyakan waktu", "When does your shift wrap up?"],
                        vec!["How come", "Kok bisa? (kasual)", "How come you know Rust so well?"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "How come the street is so empty tonight? Is there a holiday?",
                    phonetic: "hau kam dhe striit iz so emp-ti tu-nait? iz dher e ho-li-dei",
                    id: "Kok jalanan sepi banget malam ini ya? Lagi hari libur?",
                    context: "'How come' tanpa membalik 'is' ke depan",
                },
                ExampleSentence {
                    en: "We closed early because of a sudden power outage.",
                    phonetic: "wi klouzd er-li bi-koz ov e sa-den pau-er au-tij",
                    id: "Kami tutup lebih awal karena mati listrik mendadak.",
                    context: "'Because of' diikuti frasa benda 'a sudden power outage'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Ngobrol Soal Proyek & Kebiasaan Belajar",
                lines: vec![
                    DialogueLine {
                        speaker: "Dina",
                        en: "How come you always carry a small notebook in your pocket?",
                        id: "Kok kamu selalu bawa buku catatan kecil di sakumu?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Mostly because I like writing down new English words right when I hear them!",
                        id: "Utamanya sih karena aku suka nyatet kosakata bahasa Inggris baru pas baru dengar!",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I arrived late because traffic jam.",
                    right: "I arrived late because of the traffic jam.",
                    reason: "'Traffic jam' adalah kata benda tanpa kata kerja, jadi wajib memakai 'because of'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih susunan 'How come' yang paling benar:",
                    options: vec!["How come did you leave early?", "How come you left early?", "How come are you leave early?", "Why come you left early?"],
                    answer_index: 1,
                    explanation: "Setelah 'How come', urutan kalimat tetap seperti kalimat berita biasa ('you left early').",
                },
            ],
        },
        Chapter {
            id: 8,
            part: "Bagian I • Kosakata Dasar & Fondasi Kalimat",
            number_label: "Bab 08",
            title: "Kata Tunjuk (This, That, These, Those) & Keberadaan (There is / Are)",
            subtitle: "Menunjuk benda dekat maupun jauh secara presisi serta menyatakan ada atau tidaknya stok barang di sekitar kita.",
            level: "Pemula (Nol)",
            read_minutes: 9,
            core_analogy: "Bayangkan tanganmu menunjuk barang di etalase toko: kalau satu barang di dekat tanganmu, itu 'This'; kalau banyak di dekatmu, itu 'These'. Kalau satu di rak jauh sana, itu 'That'; kalau banyak di rak jauh sana, itu 'Those'.",
            sections: vec![
                SectionBlock {
                    heading: "1. Peta Jarak & Jumlah (This, That, These, Those)",
                    paragraphs: vec![
                        "Selain menunjuk jarak fisik, 'This' juga dipakai untuk situasi sekarang ('this morning', 'this week'), sedangkan 'That' untuk hal yang baru saja dibicarakan ('That sounds awesome!').",
                    ],
                    bullets: vec![
                        "Dekat + 1 Benda: This ('This apple is sweet').",
                        "Dekat + 2+ Benda: These ('These apples are fresh').",
                        "Jauh + 1 Benda: That ('That burger over there looks huge').",
                        "Jauh + 2+ Benda: Those ('Those boxes in the back need to be unpacked').",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Menyatakan Keberadaan dengan 'There is' & 'There are'",
                    paragraphs: vec![
                        "Jangan pernah menerjemahkan 'Ada...' di awal kalimat memakai 'Have...'. Gunakan 'There is' (tunggal/tak terhitung) atau 'There are' (jamak):",
                    ],
                    bullets: vec![
                        "Tunggal / Tak terhitung: 'There's a charger on the desk.' / 'There's no milk left.'",
                        "Jamak: 'There are fifty chapters in this book.'",
                        "Bertanya ketersediaan: 'Is there any cold water in the fridge?' / 'Are there any seats left?'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kombinasi Kata Tunjuk & Keberadaan",
                    headers: vec!["Jumlah", "Dekat", "Jauh", "Keberadaan (Ada)"],
                    rows: vec![
                        vec!["Tunggal (1)", "this (ini)", "that (itu)", "There is / There's"],
                        vec!["Jamak (2+)", "these (ini)", "those (itu)", "There are"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "There are two slices of pizza left in the fridge if you're hungry.",
                    phonetic: "dher ar tu slai-siz ov pit-sa left in dhe frij if yor hang-gri",
                    id: "Ada dua potong piza tersisa di kulkas kalau kamu lapar.",
                    context: "'There are' karena subjeknya jamak ('two slices')",
                },
                ExampleSentence {
                    en: "How much are those sneakers on the top shelf?",
                    phonetic: "hau mach ar dhouz snii-kerz on dhe top shelf",
                    id: "Berapa harga sepatu kets yang di rak paling atas sana?",
                    context: "'Those' untuk benda jamak ('sneakers') yang jaraknya jauh",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengecek Stok & Menunjuk Barang di Rak",
                lines: vec![
                    DialogueLine {
                        speaker: "Customer",
                        en: "Excuse me, is there any cold mineral water left in the cooler?",
                        id: "Permisi, apakah masih ada air mineral dingin tersisa di pendingin?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yes! There are plenty of cold bottles on that middle shelf right behind you.",
                        id: "Ada! Banyak botol dingin di rak tengah sana tepat di belakang Anda.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Have many people in the restaurant tonight.",
                    right: "There are a lot of people in the restaurant tonight.",
                    reason: "Untuk menyatakan keberadaan ('Ada...'), gunakan 'There is / There are', bukan 'Have'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi kalimat: '___ a small problem with the Wi-Fi connection today.'",
                    options: vec!["There are", "There's", "Have", "Those are"],
                    answer_index: 1,
                    explanation: "Karena 'a small problem' bersifat tunggal, gunakan 'There's' (There is).",
                },
            ],
        },
        Chapter {
            id: 9,
            part: "Bagian I • Kosakata Dasar & Fondasi Kalimat",
            number_label: "Bab 09",
            title: "Artikel (A, An, The) & Benda Terhitung vs Tak Terhitung",
            subtitle: "Menguasai trik bunyi 'a' vs 'an', kapan memakai 'the', serta satuan takaran untuk benda yang tidak bisa dihitung seperti air, uang, dan saran.",
            level: "Dasar - Menengah",
            read_minutes: 11,
            core_analogy: "Penutur asli memilih 'a' atau 'an' berdasarkan BUNYI awal saat diucapkan di telinga, bukan huruf tertulisnya. Sementara benda yang berupa cairan, bubuk, atau konsep abstrak tidak pernah memakai '-s' dan harus dibungkus dengan satuan wadah.",
            sections: vec![
                SectionBlock {
                    heading: "1. Bunyi Vokal vs Konsonan (A, An, The, Zero Article)",
                    paragraphs: vec![
                        "Perhatikan bunyi awal kata saat diucapkan: 'hour' dibaca 'au-er' (vokal → an hour), sedangkan 'university' dibaca 'yu-ni-ver-si-ti' (konsonan → a university).",
                    ],
                    bullets: vec![
                        "AN (bunyi vokal): an apple, an orange, an honest answer, an hour.",
                        "A (bunyi konsonan): a banana, a burger, a university, a one-time promo.",
                        "THE (sudah spesifik / jelas): 'Pass me the receipt on the counter.'",
                        "Tanpa Artikel (Konsep umum): 'I love coffee and music.'",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Countable vs Uncountable Nouns",
                    paragraphs: vec![
                        "Kata seperti water, rice, sugar, money, information, advice, dan equipment bersifat tak terhitung (Uncountable)—tidak boleh ditambah '-s'.",
                    ],
                    bullets: vec![
                        "Terhitung: many apples, a few questions | Tak terhitung: much time, a little sugar.",
                        "Jurus aman untuk keduanya: 'a lot of' ('a lot of friends' & 'a lot of money').",
                        "Membungkus dengan wadah: 'two bottles of water', 'a piece of advice', 'a slice of pizza'.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Benda Jebakan yang Tak Terhitung (Tanpa -s)",
                    headers: vec!["Kata Benda", "❌ Salah", "✅ Benar & Natural"],
                    rows: vec![
                        vec!["Information", "many informations", "a lot of information / some info"],
                        vec!["Advice", "an advice", "a piece of advice / some advice"],
                        vec!["Equipment", "new equipments", "new equipment"],
                        vec!["Money", "many moneys", "a lot of money / how much money"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "It took me about an hour to organize all the equipment in the back room.",
                    phonetic: "it tuk mi e-baut an au-er tu or-ge-naiz ol dhi i-kwip-ment in dhe bek ruum",
                    id: "Butuh waktu sekitar satu jam buat merapikan semua peralatan di ruang belakang.",
                    context: "'An hour' (bunyi vokal) + 'equipment' (tanpa -s)",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengecek Persediaan Barang di Gudang",
                lines: vec![
                    DialogueLine {
                        speaker: "Supervisor",
                        en: "How much receipt paper and how many shopping bags do we have left?",
                        id: "Berapa banyak kertas struk dan berapa banyak kantong belanja yang tersisa?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "We still have a lot of bags, and about five rolls of receipt paper.",
                        id: "Kita masih punya banyak kantong belanja, dan sekitar lima gulung kertas struk.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Can you give me an advice?",
                    right: "Can you give me a piece of advice? / some advice?",
                    reason: "'Advice' adalah kata benda tak terhitung sehingga tidak bisa langsung memakai 'an'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih artikel yang benar: 'She gave me ___ honest feedback in less than ___ hour.'",
                    options: vec!["an / an", "a / a", "an / a", "a / an"],
                    answer_index: 0,
                    explanation: "Baik 'honest' maupun 'hour' memiliki huruf 'h' bisu dan diawali bunyi vokal, sehingga keduanya memakai 'an'.",
                },
            ],
        },
        Chapter {
            id: 10,
            part: "Bagian I • Kosakata Dasar & Fondasi Kalimat",
            number_label: "Bab 10",
            title: "Trik Piramida Preposisi (IN, ON, AT) & Arah Gerakan",
            subtitle: "Satu logika piramida untuk menguasai waktu, tempat, transportasi, dan platform digital tanpa menghafal aturan terpisah.",
            level: "Dasar - Menengah",
            read_minutes: 10,
            core_analogy: "Bayangkan piramida terbalik: IN untuk ruang/rentang luas (tahun, bulan, kota, ruangan), ON untuk garis permukaan (hari, tanggal, nama jalan, layar HP, bus/motor), dan AT untuk titik koordinat presisi (jam tepat, alamat lengkap).",
            sections: vec![
                SectionBlock {
                    heading: "1. Piramida Waktu, Tempat & Dunia Digital",
                    paragraphs: vec![
                        "Gunakan logika dimensi ruang ini untuk memilih antara IN, ON, dan AT dalam hitungan detik:",
                    ],
                    bullets: vec![
                        "IN: in 2026, in December, in the morning, in 10 minutes | in Semarang, in my room, in a car.",
                        "ON: on Monday, on December 8th, on weekends | on Anjasmoro Street, on the desk, on a motorbike, on the bus, on WhatsApp, on my phone.",
                        "AT: at 6:00 AM, at noon, at night | at the store, at the register, at home.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Ringkasan Piramida IN – ON – AT",
                    headers: vec!["Preposisi", "Waktu", "Tempat & Media"],
                    rows: vec![
                        vec!["IN", "in 2026, in the morning, in 5 mins", "in Semarang, in the kitchen, in a car"],
                        vec!["ON", "on Monday, on Friday night", "on the table, on a bus, on Instagram"],
                        vec!["AT", "at 7:30 PM, at midnight, at night", "at Alfamart, at the corner, at work"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I'm on my way home on my motorbike—I'll text you on WhatsApp in five minutes.",
                    phonetic: "aim on mai wei houm on mai mou-ter-baik—ail tekst yu on wats-ap in faiv mi-nits",
                    id: "Aku lagi di jalan pulang naik motor—nanti aku chat di WhatsApp lima menit lagi.",
                    context: "'On my way', 'on my motorbike', 'on WhatsApp', dan 'in five minutes'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengatur Titik Ketemuan",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "Where should we meet on Saturday evening?",
                        id: "Kita ketemuan di mana Sabtu malam?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Let's meet at 7 PM at the burger spot on Wr. Supratman Street.",
                        id: "Ayo ketemu jam 7 malam di tempat burger di Jalan Wr. Supratman.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I saw the promo in Instagram.",
                    right: "I saw the promo on Instagram.",
                    reason: "Semua aplikasi, situs web, dan layar memakai preposisi 'on'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi: 'My shift starts ___ 6 AM, and I usually check messages ___ my phone first.'",
                    options: vec!["at / on", "on / in", "in / at", "at / in"],
                    answer_index: 0,
                    explanation: "Jam spesifik memakai 'at', sedangkan perangkat layar memakai 'on'.",
                },
            ],
        },

        // =====================================================================
        // BAGIAN II: MESIN WAKTU (TENSES) & KATA KERJA BANTU (BAB 11 - BAB 20)
        // =====================================================================
        Chapter {
            id: 11,
            part: "Bagian II • Mesin Waktu (Tenses) & Kata Kerja Bantu",
            number_label: "Bab 11",
            title: "Simple Present: Rutinitas, Fakta, Jadwal & Aturan -s/-es",
            subtitle: "Menceritakan kebiasaan harian, prinsip hidup, dan jadwal operasional dengan akhiran kata kerja yang tepat.",
            level: "Dasar",
            read_minutes: 9,
            core_analogy: "Simple Present bukan tentang apa yang terjadi detik ini, melainkan potret kebiasaanmu yang berulang seperti jadwal kereta api harian.",
            sections: vec![
                SectionBlock {
                    heading: "1. Kapan Memakai Simple Present & Aturan Akhiran -s/-es",
                    paragraphs: vec![
                        "Khusus subjek tunggal orang ketiga (He, She, It, my friend, the store), kata kerjanya wajib mendapat tambahan -s atau -es:",
                    ],
                    bullets: vec![
                        "Kebiasaan & Rutinitas: 'I save a portion of my income every month.'",
                        "Jadwal Tetap: 'The morning shift starts at 6 AM and ends at 3 PM.'",
                        "Aturan Ejaan He/She/It: work → works | watch → watches | go → goes | study → studies (y setelah konsonan berubah jadi -ies) | have → has.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kata Keterangan Frekuensi (Adverbs of Frequency)",
                    headers: vec!["Kata", "Persentase", "Contoh Posisi (Sebelum Verb Utama)"],
                    rows: vec![
                        vec!["Always", "100%", "I always back up my code before sleeping."],
                        vec!["Usually", "80%", "She usually takes a motorbike to work."],
                        vec!["Sometimes", "50%", "We sometimes order pizza on weekends."],
                        vec!["Rarely / Hardly ever", "10%", "I rarely drink sugary soda."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "He checks the sales recap every afternoon before heading home.",
                    phonetic: "hi cheks dhe seilz ri-kep ev-ri af-ter-nuun bi-for he-ding houm",
                    id: "Dia mengecek rekap penjualan setiap sore sebelum pulang ke rumah.",
                    context: "Subjek 'He' menambah '-s' pada 'checks'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membahas Kebiasaan Akhir Pekan",
                lines: vec![
                    DialogueLine {
                        speaker: "Dina",
                        en: "What do you usually do on your day off?",
                        id: "Kamu biasanya ngapain pas hari libur?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I usually sleep in a bit, do my laundry, and spend the afternoon building web projects.",
                        id: "Aku biasanya bangun agak siangan, nyuci baju, terus ngabisin sore bikin proyek web.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "My brother study English every night.",
                    right: "My brother studies English every night.",
                    reason: "'My brother' (He) membutuhkan akhiran '-ies' pada kata kerja 'study'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih bentuk kata kerja yang benar: 'The store ___ at 6 AM and ___ at 11 PM.'",
                    options: vec!["open / close", "opens / closes", "opening / closing", "opened / close"],
                    answer_index: 1,
                    explanation: "'The store' adalah subjek tunggal (It), sehingga kata kerja mendapat akhiran '-s'.",
                },
            ],
        },
        Chapter {
            id: 12,
            part: "Bagian II • Mesin Waktu (Tenses) & Kata Kerja Bantu",
            number_label: "Bab 12",
            title: "Present Continuous: Sedang Berlangsung & State Verbs",
            subtitle: "Menceritakan aktivitas yang sedang bergerak detik ini serta mengenal kata kerja pikiran/perasaan yang pantang memakai -ing.",
            level: "Dasar",
            read_minutes: 9,
            core_analogy: "Present Continuous adalah siaran langsung (live stream) dari apa yang sedang kamu kerjakan saat berbicara.",
            sections: vec![
                SectionBlock {
                    heading: "1. Aksi Detik Ini vs State Verbs (Tanpa -ing)",
                    paragraphs: vec![
                        "Gunakan 'am/is/are + Verb-ing' untuk aktivitas fisik yang sedang berjalan, tetapi hindari '-ing' untuk kata kerja keadaan mental:",
                    ],
                    bullets: vec![
                        "Sedang Berjalan: 'Hold on, I'm scanning the barcode right now.'",
                        "Situasi Sementara: 'I'm learning Rust this month.'",
                        "State Verbs (Jangan pakai -ing): know, understand, want, need, like, love, remember, believe → 'I need a break' (bukan 'I am needing').",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Action Verbs vs State Verbs",
                    headers: vec!["Boleh Pakai -ing (Action)", "Pantang Pakai -ing (State)"],
                    rows: vec![
                        vec!["working, eating, coding, talking", "know, understand, remember"],
                        vec!["buying, walking, checking, cooking", "want, need, prefer, like, love"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Sorry I can't answer the phone right now—I'm helping a customer at the register.",
                    phonetic: "so-ri ai kant an-ser dhe foun rait nau—aim hel-ping e kas-to-mer et dhe re-jis-ter",
                    id: "Maaf aku nggak bisa angkat telepon sekarang—aku lagi ngelayanin pelanggan di kasir.",
                    context: "Aksi yang sedang berlangsung saat itu juga",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Chat Cepat Saat Sedang Sibuk",
                lines: vec![
                    DialogueLine {
                        speaker: "Kevin",
                        en: "Hey, are you free to hop on a quick call?",
                        id: "Hei, kamu lagi senggang buat teleponan sebentar?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Give me ten minutes! I'm wrapping up my shift recap right now.",
                        id: "Kasih aku sepuluh menit! Aku lagi ngeberesin rekap shift-ku sekarang.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Oh, I am understanding what you mean now!",
                    right: "Oh, I understand what you mean now! / I get it now!",
                    reason: "'Understand' adalah State Verb sehingga tidak memakai '-ing'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah kalimat yang benar saat kamu sedang butuh bantuan sekarang?",
                    options: vec!["I am needing your help.", "I need your help right now.", "I needing your help.", "I am need your help."],
                    answer_index: 1,
                    explanation: "'Need' termasuk State Verb, sehingga tetap memakai Simple Present ('I need') meski maksudnya sekarang.",
                },
            ],
        },
        Chapter {
            id: 13,
            part: "Bagian II • Mesin Waktu (Tenses) & Kata Kerja Bantu",
            number_label: "Bab 13",
            title: "Simple Past: Cerita Masa Lalu & Cara Baca Akhiran -ed",
            subtitle: "Menceritakan pengalaman kemarin atau tadi pagi dengan lancar, termasuk melafalkan akhiran -ed tanpa terbata-bata.",
            level: "Dasar",
            read_minutes: 10,
            core_analogy: "Simple Past adalah album foto kejadian yang sudah tutup buku: waktunya jelas sudah berlalu (yesterday, last night, two hours ago).",
            sections: vec![
                SectionBlock {
                    heading: "1. Was/Were & Tiga Cara Baca Akhiran -ed",
                    paragraphs: vec![
                        "Untuk sifat/lokasi lampau gunakan 'was' (I/He/She/It) dan 'were' (You/We/They). Untuk kata kerja beraturan (Regular Verbs), tambahkan '-ed' dengan bunyi akhir yang alami:",
                    ],
                    bullets: vec![
                        "Bunyi /t/ (setelah huruf tak bersuara k, p, s, sh, ch): worked (werkt), checked (chekt), finished (fi-nisht).",
                        "Bunyi /d/ (setelah vokal & huruf bersuara l, n, r, v): lived (livd), called (kold), played (pleid).",
                        "Bunyi /id/ (hanya setelah huruf t atau d): wanted (won-tid), needed (nii-did), updated (ap-dei-tid).",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Pelafalan Akhiran -ed yang Benar",
                    headers: vec!["Kata Kerja", "Pelafalan Alami", "❌ Jangan Dibaca"],
                    rows: vec![
                        vec!["worked", "werkt", "wor-ked"],
                        vec!["fixed", "fikst", "fik-sed"],
                        vec!["cleaned", "kliind", "kli-ned"],
                        vec!["started", "star-tid", "start"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I worked the morning shift yesterday, and then I fixed two bugs last night.",
                    phonetic: "ai werkt dhe mor-ning shift yes-ter-dei, end dhen ai fikst tu bagz last nait",
                    id: "Aku masuk shift pagi kemarin, terus aku benerin dua bug tadi malam.",
                    context: "'Worked' (werkt) dan 'fixed' (fikst) untuk kejadian lampau",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Bercerita Tentang Hari Kemarin",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "How was your shift yesterday? Was it busy?",
                        id: "Gimana shift-mu kemarin? Ramai nggak?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "It was super busy in the morning, but things calmed down after lunch.",
                        id: "Ramai banget pas pagi, tapi suasananya mulai santai setelah makan siang.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "We was very tired after work.",
                    right: "We were very tired after work.",
                    reason: "Subjek 'We' berpasangan dengan 'were' di masa lampau, bukan 'was'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Bagaimana pelafalan yang tepat untuk kata 'checked'?",
                    options: vec!["che-ked", "chekt", "che-kid", "chek"],
                    answer_index: 1,
                    explanation: "Huruf 'k' tak bersuara membuat akhiran '-ed' berbunyi /t/, sehingga dibaca 'chekt'.",
                },
            ],
        },
        Chapter {
            id: 14,
            part: "Bagian II • Mesin Waktu (Tenses) & Kata Kerja Bantu",
            number_label: "Bab 14",
            title: "Irregular Verbs: Menghafal Kata Kerja Tak Beraturan Lewat Pola Bunyi",
            subtitle: "Menguasai kata kerja paling vital dalam percakapan seperti bought, went, took, dan thought dengan mengelompokkan rimanya.",
            level: "Dasar - Menengah",
            read_minutes: 11,
            core_analogy: "Jangan hafalkan Irregular Verbs dari A sampai Z. Kelompokkan berdasarkan kemiripan rima bunyinya agar otak mengingatnya seperti lirik lagu.",
            sections: vec![
                SectionBlock {
                    heading: "1. Empat Keluarga Rima Irregular Verbs",
                    paragraphs: vec![
                        "Hampir 80% percakapan masa lalu memakai kata kerja tak beraturan berikut:",
                    ],
                    bullets: vec![
                        "Kembar Tiga (V1=V2=V3): put-put-put, cut-cut-cut, cost-cost-cost, let-let-let, read-read-read (V2/V3 dibaca 'red').",
                        "Rima '-ought / -aught': buy → bought | bring → brought | think → thought | catch → caught | teach → taught.",
                        "Vokal I – A – U: drink → drank → drunk | begin → began → begun | swim → swam → swum.",
                        "Akhiran '-en': write → wrote → written | take → took → taken | speak → spoke → spoken | eat → ate → eaten.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "15 Irregular Verbs Wajib Hafal",
                    headers: vec!["V1", "V2 (Lampau)", "V3 (Sudah)", "Arti"],
                    rows: vec![
                        vec!["go", "went", "gone", "pergi"],
                        vec!["get", "got", "gotten/got", "mendapat"],
                        vec!["make", "made", "made", "membuat"],
                        vec!["take", "took", "taken", "mengambil"],
                        vec!["buy", "bought", "bought", "membeli"],
                        vec!["bring", "brought", "brought", "membawa"],
                        vec!["pay", "paid", "paid", "membayar"],
                        vec!["send", "sent", "sent", "mengirim"],
                        vec!["spend", "spent", "spent", "menghabiskan"],
                        vec!["know", "knew", "known", "tahu"],
                        vec!["think", "thought", "thought", "berpikir"],
                        vec!["find", "found", "found", "menemukan"],
                        vec!["tell", "told", "told", "memberi tahu"],
                        vec!["eat", "ate", "eaten", "makan"],
                        vec!["drink", "drank", "drunk", "minum"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I bought two double burgers and brought them back to my boarding room.",
                    phonetic: "ai bot tu da-bel ber-gerz end brot dhem bek tu mai bor-ding ruum",
                    id: "Aku beli dua burger ganda dan membawanya pulang ke kamar kosku.",
                    context: "Membedakan 'bought' (membeli) dan 'brought' (membawa)",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Menceritakan Kejadian Kemarin",
                lines: vec![
                    DialogueLine {
                        speaker: "Bima",
                        en: "Did you find that USB cable you lost?",
                        id: "Kamu nemu kabel USB yang hilang itu nggak?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yeah! I finally found it behind my desk this morning.",
                        id: "Iya! Akhirnya aku nemuin di belakang mejaku tadi pagi.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I buyed a new power bank last week.",
                    right: "I bought a new power bank last week.",
                    reason: "'Buy' berubah menjadi 'bought' di masa lampau.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Bentuk Verb 2 dari 'bring' (membawa) dan 'buy' (membeli) adalah:",
                    options: vec!["brought / bought", "bought / brought", "bringed / buyed", "brang / bang"],
                    answer_index: 0,
                    explanation: "Bring → brought (dengan 'r'), Buy → bought (tanpa 'r').",
                },
            ],
        },
        Chapter {
            id: 15,
            part: "Bagian II • Mesin Waktu (Tenses) & Kata Kerja Bantu",
            number_label: "Bab 15",
            title: "Present Perfect: Pengalaman Hidup & Hal yang 'Sudah / Baru Saja' Terjadi",
            subtitle: "Memakai 'have/has + Verb 3' untuk berbicara tentang status saat ini, pengalaman seumur hidup, serta kata 'already, just, yet, ever'.",
            level: "Menengah",
            read_minutes: 11,
            core_analogy: "Present Perfect adalah jembatan antara masa lalu dan detik ini: fokusnya bukan KAPAN kejadian itu terjadi, melainkan bahwa efek atau statusnya SUDAH beres sekarang.",
            sections: vec![
                SectionBlock {
                    heading: "1. Kapan Memakai Have/Has + Verb 3?",
                    paragraphs: vec![
                        "Gunakan Present Perfect saat waktu spesifiknya tidak disebut atau tidak penting:",
                    ],
                    bullets: vec![
                        "Baru saja selesai ('just'): 'I've just deployed the latest update.'",
                        "Sudah selesai ('already'): 'I've already paid my rent for this month.'",
                        "Belum selesai sampai sekarang ('yet' di kalimat negatif/tanya): 'Have you eaten lunch yet?' / 'Not yet.'",
                        "Pengalaman seumur hidup ('ever' / 'never'): 'Have you ever tried durian?' / 'I've been to Bali twice.'",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Formula Present Perfect",
                            formula: "Subject + have / has + Verb 3",
                            note: "Jangan cantumkan waktu lampau spesifik seperti 'yesterday' atau 'last night'!",
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Sinyal Kata Present Perfect",
                    headers: vec!["Kata", "Arti", "Contoh Alami"],
                    rows: vec![
                        vec!["Just", "Baru saja", "I've just clocked out."],
                        vec!["Already", "Sudah", "She has already sent the file."],
                        vec!["Yet", "Belum (negatif/tanya)", "I haven't finished chapter 15 yet."],
                        vec!["Ever", "Pernah (tanya)", "Have you ever coded on Android?"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I've already saved the JSON backup, so we're safe to test the new route.",
                    phonetic: "aiv ol-re-di seivd dhe jei-son be-kap, so wir seif tu test dhe nyu ruut",
                    id: "Aku sudah menyimpan cadangan JSON-nya, jadi aman buat ngetes rute barunya.",
                    context: "Status saat ini sudah siap berkat aksi yang telah selesai",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengecek Status Pekerjaan & Makan",
                lines: vec![
                    DialogueLine {
                        speaker: "Rizal",
                        en: "Hey, have you grabbed dinner yet?",
                        id: "Hei, kamu udah makan malam belum?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Not yet! I've just finished my shift, so I'm heading to the food court now.",
                        id: "Belum! Aku baru aja kelar shift, jadi sekarang lagi jalan ke pujasera.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I have finished my work two hours ago.",
                    right: "I finished my work two hours ago.",
                    reason: "Karena ada keterangan waktu spesifik ('two hours ago'), wajib memakai Simple Past ('finished').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah cara alami bertanya 'Apakah kamu pernah ke Jakarta?'",
                    options: vec!["Did you ever went to Jakarta?", "Have you ever been to Jakarta?", "Are you ever go to Jakarta?", "Have you ever go to Jakarta?"],
                    answer_index: 1,
                    explanation: "Untuk pengalaman perjalanan hingga sekarang, gunakan 'Have you ever been to...'.",
                },
            ],
        },
        Chapter {
            id: 16,
            part: "Bagian II • Mesin Waktu (Tenses) & Kata Kerja Bantu",
            number_label: "Bab 16",
            title: "Past Continuous & Present Perfect Continuous (Durasi & Interupsi)",
            subtitle: "Menceritakan aktivitas yang sedang berlangsung di masa lalu saat kejadian lain memotong, serta aksi yang masih berlanjut dari tadi.",
            level: "Menengah",
            read_minutes: 10,
            core_analogy: "Bayangkan kamu sedang menonton film (aksi panjang: Past Continuous), tiba-tiba HP-mu berdering (interupsi singkat: Simple Past). Itulah 'I was watching a movie when my phone rang.'",
            sections: vec![
                SectionBlock {
                    heading: "1. Aksi Panjang yang Terpotong & Durasi Hingga Kini",
                    paragraphs: vec![
                        "Gunakan kedua pola ini untuk memberi konteks latar belakang cerita yang hidup:",
                    ],
                    bullets: vec![
                        "Past Continuous ('was/were + Verb-ing'): 'I was walking home when it started raining.' (Aku lagi jalan pulang pas tiba-tiba hujan turun.)",
                        "Present Perfect Continuous ('have/has been + Verb-ing'): Menekankan berapa lama kamu sudah melakukan sesuatu dari tadi sampai detik ini → 'I've been coding for three hours straight!' (Aku udah ngoding tiga jam nonstop!).",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Perbandingan Dua Pola Continuous",
                    headers: vec!["Pola", "Fungsi", "Contoh"],
                    rows: vec![
                        vec!["was/were + V-ing", "Sedang terjadi di masa lalu", "I was sleeping when you called."],
                        vec!["have/has been + V-ing", "Mulai dari tadi, masih lanjut", "I've been waiting for 15 minutes."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I've been saving money every month since I started my job in Semarang.",
                    phonetic: "aiv biin sei-ving ma-ni ev-ri manth sins ai star-ted mai job in Se-ma-rang",
                    id: "Aku sudah menabung setiap bulan sejak aku mulai kerja di Semarang.",
                    context: "Kebiasaan yang dimulai di masa lalu dan masih berlanjut sekarang",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Menjelaskan Kenapa Tidak Mengangkat Telepon",
                lines: vec![
                    DialogueLine {
                        speaker: "Dina",
                        en: "I called you around 8 PM last night—what were you doing?",
                        id: "Aku telepon kamu sekitar jam 8 malam tadi—kamu lagi ngapain?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Sorry! I was taking a shower when you called, and my phone was on silent.",
                        id: "Maaf! Aku lagi mandi pas kamu telepon, dan HP-ku lagi di-silent.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I am learning English since two years.",
                    right: "I've been learning English for two years.",
                    reason: "Durasi dari masa lalu hingga kini memakai 'have been + Verb-ing' dan 'for' (selama).",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi: 'I ___ a burger when my friend walked into the restaurant.'",
                    options: vec!["was eating", "am eating", "eat", "have eaten"],
                    answer_index: 0,
                    explanation: "Aktivitas yang sedang berlangsung di masa lalu saat kejadian lain masuk memakai 'was eating'.",
                },
            ],
        },
        Chapter {
            id: 17,
            part: "Bagian II • Mesin Waktu (Tenses) & Kata Kerja Bantu",
            number_label: "Bab 17",
            title: "Membicarakan Masa Depan: Will vs Going To vs Present Continuous",
            subtitle: "Memilih antara keputusan spontan, niat yang sudah direncanakan, dan jadwal pasti dengan orang lain.",
            level: "Dasar - Menengah",
            read_minutes: 10,
            core_analogy: "'Will' adalah kilat spontan yang muncul detik ini; 'Going to' adalah rencana yang sudah kamu masak di kepala; 'Present Continuous' adalah janji yang sudah dikunci di kalender.",
            sections: vec![
                SectionBlock {
                    heading: "1. Tiga Level Kepastian Masa Depan",
                    paragraphs: vec![
                        "Gunakan perbedaan ini agar maksud rencanamu terdengar presisi:",
                    ],
                    bullets: vec![
                        "Will ('ll) → Spontan saat itu juga / janji / tawaran: 'Your bag looks heavy—I'll help you carry it!'",
                        "Going to (gonna) → Niat yang sudah dipikirkan sebelum bicara: 'I'm going to upgrade my phone next year.'",
                        "Present Continuous → Jadwal pasti yang sudah disepakati: 'I'm meeting my podcast guest at 4 PM tomorrow.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Memilih Bentuk Masa Depan yang Tepat",
                    headers: vec!["Situasi", "Bentuk", "Contoh"],
                    rows: vec![
                        vec!["Keputusan spontan", "will ('ll)", "Hold on, I'll send you the link right now."],
                        vec!["Niat pribadi", "going to", "I'm going to save 30% of my paycheck."],
                        vec!["Janji temu pasti", "am/is/are + V-ing", "We're grabbing burgers tonight at 8."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I'm going to review five chapters tonight, and I'll text you once I'm done.",
                    phonetic: "aim go-ing tu ri-vyu faiv chep-terz tu-nait, end ail tekst yu wans aim dan",
                    id: "Aku berencana ngulang lima bab malam ini, dan nanti aku kabari begitu kelar.",
                    context: "Kombinasi rencana ('going to') dan janji ('I'll')",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Menyusun Rencana Akhir Pekan",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "What are you doing this Sunday afternoon?",
                        id: "Kamu ngapain Minggu sore ini?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I'm going to rest in the morning, and then I'm meeting Bima at 5 PM for coffee.",
                        id: "Aku mau istirahat paginya, terus aku ada janji ketemu Bima jam 5 sore buat ngopi.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "The phone is ringing! I am going to answer it.",
                    right: "The phone is ringing! I'll get it!",
                    reason: "Reaksi spontan saat telepon berbunyi memakai 'will' ('I'll'), bukan 'going to'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Temanmu berkata 'I forgot my wallet!' dan kamu langsung menawarkan bayar. Jawaban paling tepat:",
                    options: vec!["No worries, I'll cover it!", "No worries, I going to cover it!", "No worries, I cover it yesterday.", "No worries, I am cover it."],
                    answer_index: 0,
                    explanation: "Tawaran spontan saat itu juga menggunakan 'will' ('I'll').",
                },
            ],
        },
        Chapter {
            id: 18,
            part: "Bagian II • Mesin Waktu (Tenses) & Kata Kerja Bantu",
            number_label: "Bab 18",
            title: "Modal Verbs I: Can, Could, May, Might (Kemampuan, Izin & Peluang)",
            subtitle: "Meminta bantuan dengan sopan, menanyakan izin, serta menyatakan kemungkinan 50:50 secara alami.",
            level: "Dasar - Menengah",
            read_minutes: 10,
            core_analogy: "Modal verbs adalah tombol volume kesopanan: 'Can' adalah volume santai untuk teman, 'Could' adalah volume ramah untuk rekan kerja/pelanggan, dan 'Might' untuk tebakan yang belum pasti.",
            sections: vec![
                SectionBlock {
                    heading: "1. Meminta Tolong & Menyatakan Kemungkinan",
                    paragraphs: vec![
                        "Ingat: setelah modal verb, kata kerja SELALU kembali ke Verb 1 murni tanpa 'to' dan tanpa '-s'.",
                    ],
                    bullets: vec![
                        "Can vs Could: 'Can you pass the sauce?' (teman) vs 'Could you please check this barcode?' (pelanggan/rekan).",
                        "Might / May (Mungkin): 'It might rain tonight, so bring a jacket.'",
                        "Be able to (Mampu/Bisa di segala waktu): 'I'll be able to finish it by tomorrow.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Tingkat Kesopanan Permintaan",
                    headers: vec!["Ungkapan", "Situasi", "Contoh"],
                    rows: vec![
                        vec!["Can you...?", "Teman akrab", "Can you send me that photo?"],
                        vec!["Could you...?", "Sopan / Umum", "Could you repeat your phone number?"],
                        vec!["May I...?", "Sangat sopan", "May I help you with those bags?"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Could you do me a quick favor and watch the counter for two minutes?",
                    phonetic: "kud yu du mi e kwik fei-ver end woch dhe kaun-ter for tu mi-nits",
                    id: "Bisa minta tolong sebentar jagain meja kasir dua menit?",
                    context: "'Could you do me a quick favor' sangat sopan dan bersahabat",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Meminta Bantuan & Memprediksi Cuaca",
                lines: vec![
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Hey, could you cover for me while I grab water from the back?",
                        id: "Hei, bisa tolong jagain sebentar selagi aku ambil air di belakang?",
                    },
                    DialogueLine {
                        speaker: "Raka",
                        en: "Sure, no problem! By the way, take your raincoat when you leave—it might pour later.",
                        id: "Siap, aman! Ngomong-ngomong, bawa jas hujan pas pulang ya—nanti mungkin hujan deras.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "He can speaks three languages.",
                    right: "He can speak three languages.",
                    reason: "Setelah 'can', kata kerja tidak boleh ditambah '-s'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah kalimat yang paling tepat untuk menyatakan 'Mungkin saya datang agak terlambat'?",
                    options: vec!["I might be a bit late.", "I might to be a bit late.", "I mights be a bit late.", "I can to be late."],
                    answer_index: 0,
                    explanation: "'Might' langsung diikuti Verb 1 murni ('be') tanpa 'to'.",
                },
            ],
        },
        Chapter {
            id: 19,
            part: "Bagian II • Mesin Waktu (Tenses) & Kata Kerja Bantu",
            number_label: "Bab 19",
            title: "Modal Verbs II: Should, Had Better, Must & Have To",
            subtitle: "Memberi saran hangat, peringatan mendesak agar terhindar dari masalah, serta membedakan kewajiban pribadi vs aturan kerja.",
            level: "Menengah",
            read_minutes: 10,
            core_analogy: "'Should' adalah saran sahabat ('Kamu sebaiknya istirahat'); 'Had better' adalah peringatan berisiko ('Mending kamu simpan kodenya sekarang sebelum HP-nya mati!'); 'Have to' adalah aturan dari luar.",
            sections: vec![
                SectionBlock {
                    heading: "1. Saran, Peringatan & Kewajiban",
                    paragraphs: vec![
                        "Membedakan keempat kata ini membuat nada bicaramu jauh lebih akurat:",
                    ],
                    bullets: vec![
                        "Should (Saran baik): 'You should try the mozzarella burger here.'",
                        "Had better / 'd better (Saran mendesak kalau tidak mau kena masalah): 'You'd better leave now before traffic gets crazy.'",
                        "Have to (Aturan kerja/eksternal): 'I have to wear a uniform during my shift.'",
                        "Don't have to (Tidak wajib / santai saja): 'You don't have to pay me back today—whenever you're ready.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Perbedaan Mustn't vs Don't Have To",
                    headers: vec!["Ungkapan", "Arti", "Contoh"],
                    rows: vec![
                        vec!["Mustn't", "Dilarang keras!", "You mustn't share your password with anyone."],
                        vec!["Don't have to", "Tidak wajib (bebas)", "You don't have to print the receipt unless asked."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "You'd better plug in your phone now—it's down to 4 percent!",
                    phonetic: "yud be-ter plag in yor foun nau—its daun tu for per-sent",
                    id: "Mending kamu colokin cas HP-mu sekarang—baterainya tinggal 4 persen!",
                    context: "'You'd better' untuk saran cepat mencegah masalah",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Memberi Saran Kerja & Istirahat",
                lines: vec![
                    DialogueLine {
                        speaker: "Bima",
                        en: "Do I have to stay after 3 PM today?",
                        id: "Aku wajib lembur lewat jam 3 sore hari ini nggak?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "No, you don't have to! Everything is already restocked, so you should go home and get some rest.",
                        id: "Nggak wajib kok! Semuanya udah diisi ulang, jadi kamu sebaiknya pulang dan istirahat.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "You don't must pay now.",
                    right: "You don't have to pay right now.",
                    reason: "Untuk menyatakan 'tidak perlu/tidak wajib', gunakan 'don't have to', bukan 'don't must'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Apa arti 'You don't have to bring anything'?",
                    options: vec!["Kamu dilarang membawa apa pun.", "Kamu tidak wajib membawa apa-apa.", "Kamu harus membawa semuanya.", "Kamu lupa membawa barang."],
                    answer_index: 1,
                    explanation: "'Don't have to' berarti tidak ada kewajiban (opsional).",
                },
            ],
        },
        Chapter {
            id: 20,
            part: "Bagian II • Mesin Waktu (Tenses) & Kata Kerja Bantu",
            number_label: "Bab 20",
            title: "Would & Used To: Kebiasaan Dulu & Permintaan Super Sopan",
            subtitle: "Menceritakan kebiasaan masa lalu yang kini sudah berubah ('Dulu aku sering...') serta memesan makanan/jasa dengan elegan.",
            level: "Menengah",
            read_minutes: 10,
            core_analogy: "'Used to' adalah kaca spion masa lalu—hal yang dulu rutin kamu lakukan, tapi sekarang sudah tidak lagi. Sementara 'Would' adalah sarung tangan sutra untuk memperhalus keinginanmu.",
            sections: vec![
                SectionBlock {
                    heading: "1. Used To vs Be Used To",
                    paragraphs: vec![
                        "Hati-hati dengan dua frasa yang mirip tapi berbeda makna ini:",
                    ],
                    bullets: vec![
                        "Used to + Verb 1 (Dulu terbiasa, sekarang tidak): 'I used to stay up until 3 AM, but now I sleep earlier.'",
                        "Be used to + Verb-ing (Sudah terbiasa sekarang): 'I'm used to waking up at 5 AM now.' (Aku sudah terbiasa bangun jam 5 pagi sekarang.)",
                        "Would like / Would you mind (Sopan): 'I'd like an iced americano, please.' / 'Would you mind opening the window?'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Used to vs Be used to",
                    headers: vec!["Pola", "Bentuk Setelahnya", "Arti"],
                    rows: vec![
                        vec!["I used to + V1", "Verb 1 murni", "Dulu saya pernah/sering... (sekarang tidak)"],
                        vec!["I'm used to + V-ing", "Verb-ing / Benda", "Saya sudah terbiasa dengan..."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I used to think coding required an expensive laptop, but now I'm used to building apps on my phone.",
                    phonetic: "ai yuust tu think ko-ding ri-kwai-erd an eks-pen-siv lep-top, bat nau aim yuust tu bil-ding eps on mai foun",
                    id: "Dulu aku ngira ngoding butuh laptop mahal, tapi sekarang aku udah terbiasa bikin aplikasi di HP.",
                    context: "Mengontraskan 'used to + V1' dengan 'I'm used to + V-ing'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Memesan Minuman & Berbagi Cerita Dulu",
                lines: vec![
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I'd like a large iced lemon tea, please. Oh, and would you mind adding extra ice?",
                        id: "Saya pesan es teh lemon ukuran besar, tolong. Oh, dan keberatan nggak nambahin es ekstra?",
                    },
                    DialogueLine {
                        speaker: "Barista",
                        en: "Not at all! Coming right up.",
                        id: "Sama sekali nggak keberatan! Segera disiapkan.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I am used to wake up early now.",
                    right: "I am used to waking up early now.",
                    reason: "Setelah 'am/is/are used to', kata kerja wajib berbentuk Verb-ing ('waking').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih kalimat yang benar untuk 'Dulu aku sering makan mi instan tiap malam':",
                    options: vec!["I used to eat instant noodles every night.", "I am used to eat instant noodles.", "I use to eating instant noodles.", "I used to ate instant noodles."],
                    answer_index: 0,
                    explanation: "'Used to + Verb 1' ('eat') menyatakan kebiasaan masa lalu.",
                },
            ],
        },

        // =====================================================================
        // BAGIAN III: STRUKTUR KALIMAT MATANG & PRESISI MAKNA (BAB 21 - BAB 30)
        // =====================================================================
        Chapter {
            id: 21,
            part: "Bagian III • Struktur Kalimat Matang & Presisi Makna",
            number_label: "Bab 21",
            title: "Adjectives vs Adverbs & Nuansa Emosi (-ed vs -ing)",
            subtitle: "Membedakan 'bored vs boring', 'good vs well', serta 'hard vs hardly' agar tidak salah menyampaikan perasaan.",
            level: "Menengah",
            read_minutes: 11,
            core_analogy: "Akhiran '-ing' adalah penyebab emosi di luar dirimu (filmnya membosankan = boring); akhiran '-ed' adalah emosi yang kamu rasakan di hati (kamu bosan = bored).",
            sections: vec![
                SectionBlock {
                    heading: "1. Pasangan -ing vs -ed & Kata Keterangan Pengecualian",
                    paragraphs: vec![
                        "Gunakan '-ly' untuk menjelaskan cara aksi dilakukan ('runs smoothly'), kecuali beberapa kata jebakan berikut:",
                    ],
                    bullets: vec![
                        "Boring vs Bored | Tiring vs Tired | Confusing vs Confused | Exciting vs Excited.",
                        "Good (sifat benda) → Well (cara melakukan aksi): 'She speaks English well.'",
                        "Hard (giat/keras) vs Hardly (hampir tidak): 'He works hard' ≠ 'He hardly works'.",
                        "Late (terlambat) vs Lately (akhir-akhir ini): 'I've been busy lately.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Pasangan Emosi & Adverb Penting",
                    headers: vec!["Sumber (-ing)", "Perasaan (-ed)", "Contoh"],
                    rows: vec![
                        vec!["tiring (melelahkan)", "tired (lelah)", "A tiring shift makes me tired."],
                        vec!["confusing (membingungkan)", "confused (bingung)", "The error is confusing; I'm confused."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "The new app runs super smoothly, and I'm really excited to share it.",
                    phonetic: "dhe nyu ep ranz su-per smuuth-li, end aim ri-li ik-sai-ted tu sher it",
                    id: "Aplikasi barunya berjalan sangat mulus, dan aku bersemangat banget buat membagikannya.",
                    context: "Adverb 'smoothly' + perasaan diri 'excited'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membahas Pekerjaan & Kondisi Akhir-akhir Ini",
                lines: vec![
                    DialogueLine {
                        speaker: "Andi",
                        en: "You look tired—have you been working double shifts lately?",
                        id: "Kamu kelihatan capek—kamu kerja double shift akhir-akhir ini?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yeah, it's been a tiring week, so I'm definitely sleeping early tonight.",
                        id: "Iya, minggu ini lumayan melelahkan, jadi malam ini aku pasti tidur lebih awal.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I am so boring when the store is empty.",
                    right: "I get so bored when the store is empty.",
                    reason: "'Boring' artinya dirimu yang membosankan; 'bored' artinya kamu merasa bosan.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih kata yang tepat: 'He plays guitar really ___.'",
                    options: vec!["good", "well", "goodly", "better than"],
                    answer_index: 1,
                    explanation: "Untuk menjelaskan kata kerja 'plays', gunakan adverb 'well'.",
                },
            ],
        },
        Chapter {
            id: 22,
            part: "Bagian III • Struktur Kalimat Matang & Presisi Makna",
            number_label: "Bab 22",
            title: "Perbandingan Tingkat Lanjut (Comparatives, Superlatives & As...As)",
            subtitle: "Membandingkan dua pilihan dengan bumbu intensitas ('way faster', 'slightly cheaper', 'by far the best').",
            level: "Menengah",
            read_minutes: 10,
            core_analogy: "Bumbu intensitas membuat perbandingan terasa hidup: pakai 'a bit / slightly' untuk selisih tipis, dan 'way / much' untuk selisih jauh.",
            sections: vec![
                SectionBlock {
                    heading: "1. Mengukur Selisih Tipis vs Selisih Jauh",
                    paragraphs: vec![
                        "Jangan pernah menggabungkan 'more' dengan akhiran '-er' secara bersamaan:",
                    ],
                    bullets: vec![
                        "Selisih besar: 'Rust is way faster than interpreted scripts.'",
                        "Selisih tipis: 'This combo is slightly more expensive, but worth it.'",
                        "Terbaik mutlak: 'This is by far the best burger in Semarang.'",
                        "Setara: 'Coding on a phone isn't as hard as it looks.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Bentuk Perbandingan Tak Beraturan",
                    headers: vec!["Dasar", "Lebih (-er)", "Paling (The -est)"],
                    rows: vec![
                        vec!["good", "better", "the best"],
                        vec!["bad", "worse", "the worst"],
                        vec!["far", "farther / further", "the farthest / furthest"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "The double cheese combo is way more filling than the regular one.",
                    phonetic: "dhe da-bel chiiz kom-bo iz wei mor fi-ling dhan dhe re-gyu-ler wan",
                    id: "Paket double cheese jauh lebih mengenyangkan daripada yang biasa.",
                    context: "'Way more + adjective + than'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Memilih Paket Internet atau Menu",
                lines: vec![
                    DialogueLine {
                        speaker: "Rizal",
                        en: "Should we get the medium pizza or the large one?",
                        id: "Kita pesan piza ukuran sedang atau yang besar?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Let's get the large—it's only slightly pricier, and we get way more slices!",
                        id: "Ambil yang besar aja—harganya cuma sedikit lebih mahal, dan potongannya jauh lebih banyak!",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "This server is more faster than before.",
                    right: "This server is much faster than before.",
                    reason: "Jangan menggabungkan 'more' dan '-er' sekaligus.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah kalimat yang tepat untuk 'Ini sejauh ini adalah kopi terenak'?",
                    options: vec!["This is by far the best coffee.", "This is by far the better coffee.", "This is more best coffee.", "This is the most good coffee."],
                    answer_index: 0,
                    explanation: "Bentuk superlative dari 'good' adalah 'the best'.",
                },
            ],
        },
        Chapter {
            id: 23,
            part: "Bagian III • Struktur Kalimat Matang & Presisi Makna",
            number_label: "Bab 23",
            title: "Kata Penghubung Logika (Although, Unless, While, As Soon As)",
            subtitle: "Menyambung kalimat pendek menjadi alur cerita yang matang serta mencegah tabrakan kata penghubung ganda.",
            level: "Menengah",
            read_minutes: 11,
            core_analogy: "Kata penghubung adalah engsel pintu antar-ide. Satu pintu hanya butuh satu engsel—jangan pasang 'Although' dan 'But' sekaligus.",
            sections: vec![
                SectionBlock {
                    heading: "1. Lima Engsel Kalimat Manusiawi",
                    paragraphs: vec![
                        "Gunakan kata penghubung ini untuk mengalirkan ide sebab-akibat, syarat, dan waktu:",
                    ],
                    bullets: vec![
                        "Even though / Although (Meskipun): 'Even though I was tired, I still practiced for 15 minutes.'",
                        "Unless (Kecuali jika / Kalau tidak): 'The app won't compile unless you fix that typo.'",
                        "As soon as (Segera setelah / Begitu): 'I'll message you as soon as I clock out.'",
                        "While (Selagi bersamaan): 'I listen to music while I clean my room.'",
                        "On top of that (Ditambah lagi): 'The price is cheap; on top of that, the quality is great.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Hindari Tabrakan Penghubung Ganda",
                    headers: vec!["❌ Salah (Ganda)", "✅ Benar (Pilih Satu)"],
                    rows: vec![
                        vec!["Although it rained, but I went out.", "Although it rained, I went out."],
                        vec!["Because I was late, so I took a taxi.", "Because I was late, I took a taxi."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I'll send you the updated file as soon as I get back to my room.",
                    phonetic: "ail send yu dhi ap-dei-ted fail ez suun ez ai get bek tu mai ruum",
                    id: "Aku bakal ngirim file terbarunya begitu aku sampai di kamar kos.",
                    context: "'As soon as' + Simple Present untuk kejadian segera di masa depan",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Koordinasi Jadwal & Tugas",
                lines: vec![
                    DialogueLine {
                        speaker: "Kevin",
                        en: "When can we test the new search endpoint?",
                        id: "Kapan kita bisa ngetes endpoint pencarian barunya?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "As soon as I finish my shift at 3 PM, I'll push the code so we can test it.",
                        id: "Begitu aku kelar shift jam 3 sore, aku bakal push kodenya biar bisa kita tes.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Even though it is small, but my room is comfortable.",
                    right: "Even though it is small, my room is comfortable.",
                    reason: "Jangan memakai 'even though' dan 'but' dalam satu kalimat.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Apa arti kalimat 'You won't improve unless you practice out loud'?",
                    options: vec!["Kamu tidak akan berkembang kecuali kamu berlatih bersuara lantang.", "Kamu pasti berkembang tanpa berlatih.", "Meskipun kamu berlatih, kamu tidak berkembang.", "Kamu berkembang karena berlatih diam-diam."],
                    answer_index: 0,
                    explanation: "'Unless' bermakna 'kecuali jika / kalau tidak'.",
                },
            ],
        },
        Chapter {
            id: 24,
            part: "Bagian III • Struktur Kalimat Matang & Presisi Makna",
            number_label: "Bab 24",
            title: "Kalimat Perintah, Ajakan & Larangan Halus (Imperatives & Let's)",
            subtitle: "Memberi instruksi jelas tanpa terdengar galak, mengajak teman nongkrong ('Let's...', 'How about...'), dan menegur secara sopan.",
            level: "Dasar - Menengah",
            read_minutes: 9,
            core_analogy: "Kalimat perintah dalam bahasa Inggris langsung dimulai dengan Verb 1 tanpa subjek ('Tap here'), tetapi menambahkan 'Just' atau 'Please' di depannya mengubah nada perintah menjadi panduan ramah.",
            sections: vec![
                SectionBlock {
                    heading: "1. Instruksi Ramah & Ajakan Natural",
                    paragraphs: vec![
                        "Gunakan variasi ini saat memandu pelanggan atau mengajak teman:",
                    ],
                    bullets: vec![
                        "Instruksi ramah: 'Just scan the QR code right here.' / 'Make sure to save your changes.'",
                        "Larangan halus: 'Don't forget to lock the door.' / 'Try not to stay up too late.'",
                        "Ajakan langsung: 'Let's grab some street food!'",
                        "Ajakan meminta pendapat: 'How about ordering pizza tonight?' / 'Why don't we take a short break?'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Dari Perintah Kaku ke Panduan Ramah",
                    headers: vec!["Kaku", "Ramah & Natural"],
                    rows: vec![
                        vec!["Wait here.", "Just hang tight for a second, please."],
                        vec!["Type your number.", "Go ahead and type your phone number here."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Go ahead and scan the QRIS code whenever you're ready.",
                    phonetic: "gou e-hed end sken dhe kyu-ris koud we-ne-ver yor re-di",
                    id: "Silakan langsung scan kode QRIS-nya kapan pun Anda siap.",
                    context: "'Go ahead and...' adalah pembuka instruksi yang sangat ramah",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengajak Teman Makan & Beristirahat",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "We've been working nonstop since morning. Why don't we take a ten-minute break?",
                        id: "Kita udah kerja nonstop dari pagi. Gimana kalau kita istirahat sepuluh menit?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Great idea! Let's grab some cold drinks from the chiller.",
                        id: "Ide bagus! Ayo ambil minuman dingin dari lemari pendingin.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Let's we go home now.",
                    right: "Let's go home now.",
                    reason: "'Let's' sudah merupakan singkatan dari 'Let us', jadi jangan tambahkan 'we'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi ajakan berikut: 'How about ___ a burger after our shift?'",
                    options: vec!["grab", "grabbing", "to grab", "grabbed"],
                    answer_index: 1,
                    explanation: "Setelah preposisi 'about' dalam 'How about...', kata kerja wajib memakai Verb-ing ('grabbing').",
                },
            ],
        },
        Chapter {
            id: 25,
            part: "Bagian III • Struktur Kalimat Matang & Presisi Makna",
            number_label: "Bab 25",
            title: "Gerund (Verb-ing sebagai Benda) vs Infinitive (To + Verb 1)",
            subtitle: "Mengetahui kata kerja mana yang wajib diikuti -ing ('enjoy, finish, mind') dan mana yang wajib diikuti 'to' ('decide, plan, afford').",
            level: "Menengah",
            read_minutes: 11,
            core_analogy: "Ketika dua kata kerja bertemu bersebelahan dalam satu kalimat, kata kerja kedua harus mengubah wujudnya menjadi Gerund (-ing) atau Infinitive (to + V1) tergantung kata kerja di depannya.",
            sections: vec![
                SectionBlock {
                    heading: "1. Kelompok Wajib -ing vs Wajib To + V1",
                    paragraphs: vec![
                        "Hafalkan kelompok paling sering muncul dalam kehidupan sehari-hari:",
                    ],
                    bullets: vec![
                        "Wajib Verb-ing (Gerund): enjoy, finish, keep, avoid, mind, suggest, end up → 'I enjoy building web apps.' / 'Keep practicing!'",
                        "Wajib To + Verb 1 (Infinitive): want, need, decide, plan, hope, promise, learn, afford → 'I decided to learn Rust.' / 'I can't afford to waste time.'",
                        "Setelah semua Preposisi (in, on, at, for, after, before, without, instead of): SELALU Verb-ing → 'Thanks for helping me!'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Perubahan Makna: Stop + -ing vs Stop + to V1",
                    headers: vec!["Bentuk", "Arti", "Contoh"],
                    rows: vec![
                        vec!["stop + Verb-ing", "Berhenti melakukan kebiasaan", "He stopped drinking soda."],
                        vec!["stop + to Verb 1", "Berhenti berjalan demi melakukan hal lain", "We stopped to buy cold water."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Thanks so much for covering my shift earlier—I really appreciate it!",
                    phonetic: "thenks sou mach for ka-ve-ring mai shift er-li-er—ai ri-li e-pri-shi-eit it",
                    id: "Makasih banyak udah ngegantiin shift-ku tadi—aku sangat menghargainya!",
                    context: "Preposisi 'for' wajib diikuti Verb-ing ('covering')",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membahas Rencana Belajar & Kebiasaan",
                lines: vec![
                    DialogueLine {
                        speaker: "Dina",
                        en: "Do you mind explaining how this search filter works?",
                        id: "Kamu keberatan nggak ngejelasin gimana filter pencarian ini bekerja?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Not at all! I actually enjoy explaining code—let me show you.",
                        id: "Nggak sama sekali! Aku malah senang ngejelasin kode—biar aku tunjukin.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I finished to write the report.",
                    right: "I finished writing the report.",
                    reason: "Kata kerja 'finish' wajib diikuti bentuk Verb-ing ('writing').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih bentuk yang benar: 'She avoided ___ in rush-hour traffic.'",
                    options: vec!["driving", "to drive", "drive", "drove"],
                    answer_index: 0,
                    explanation: "'Avoid' selalu diikuti Gerund (Verb-ing).",
                },
            ],
        },
        Chapter {
            id: 26,
            part: "Bagian III • Struktur Kalimat Matang & Presisi Makna",
            number_label: "Bab 26",
            title: "Passive Voice: Mengalihkan Fokus ke Hasil & Proses",
            subtitle: "Memakai 'To Be + Verb 3' saat pelakunya tidak penting atau tidak diketahui, seperti status paket, transaksi, dan pembaruan sistem.",
            level: "Menengah",
            read_minutes: 10,
            core_analogy: "Kalimat pasif memutar lampu sorot dari SIAPA yang mengerjakan ke APA yang sudah beres ('Paketnya sudah dikirim!', 'Bug-nya sudah diperbaiki!').",
            sections: vec![
                SectionBlock {
                    heading: "1. Formula To Be + Verb 3 di Berbagai Waktu",
                    paragraphs: vec![
                        "Pastikan 'To Be' menyesuaikan jumlah benda dan waktunya:",
                    ],
                    bullets: vec![
                        "Sekarang: 'All orders are packed carefully.'",
                        "Lampau: 'The website was deployed last night.'",
                        "Sudah beres: 'The payment has been confirmed.'",
                        "Dengan Modal: 'This file can be downloaded offline.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Aktif vs Pasif",
                    headers: vec!["Aktif", "Pasif"],
                    rows: vec![
                        vec!["They delivered my package.", "My package was delivered."],
                        vec!["We update prices every Monday.", "Prices are updated every Monday."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "All 50 chapters are stored directly in memory for instant search.",
                    phonetic: "ol fif-ti chep-terz ar stord di-rekt-li in me-mo-ri for in-stent serch",
                    id: "Seluruh 50 bab disimpan langsung di memori untuk pencarian instan.",
                    context: "Passive voice teknis yang bersih dan jelas",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengecek Status Pesanan & Pengiriman",
                lines: vec![
                    DialogueLine {
                        speaker: "Customer",
                        en: "Has my online order been shipped yet?",
                        id: "Apakah pesanan online saya sudah dikirim?",
                    },
                    DialogueLine {
                        speaker: "Admin",
                        en: "Yes! It was picked up by the courier an hour ago.",
                        id: "Sudah! Paketnya baru dijemput kurir satu jam lalu.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "The bug was fix yesterday.",
                    right: "The bug was fixed yesterday.",
                    reason: "Setelah 'was/were', wajib memakai Verb 3 ('fixed').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Ubah ke pasif: 'Someone stole my helmet.' → 'My helmet ___.'",
                    options: vec!["was stolen", "was stole", "is steal", "were stolen"],
                    answer_index: 0,
                    explanation: "Verb 3 dari 'steal' adalah 'stolen', berpasangan dengan 'was' untuk subjek tunggal.",
                },
            ],
        },
        Chapter {
            id: 27,
            part: "Bagian III • Struktur Kalimat Matang & Presisi Makna",
            number_label: "Bab 27",
            title: "Causative (Have / Get Something Done): Jasa, Servis & Perbaikan",
            subtitle: "Ungkapan wajib saat meminta teknisi, barbershop, atau bengkel mengerjakan sesuatu untuk kita.",
            level: "Menengah",
            read_minutes: 9,
            core_analogy: "Kalau kamu bilang 'I cut my hair', artinya kamu gunting rambut sendiri. Kalau ke tukang cukur, penutur asli berkata 'I got my hair cut.'",
            sections: vec![
                SectionBlock {
                    heading: "1. Pola Get / Have + Benda + Verb 3",
                    paragraphs: vec![
                        "Gunakan pola ini untuk semua jasa perbaikan dan perawatan:",
                    ],
                    bullets: vec![
                        "Servis HP/motor: 'I need to get my screen protector replaced.' / 'I got my motorbike serviced.'",
                        "Potong rambut: 'Where do you get your hair cut?'",
                        "Musibah: 'He got his wallet stolen on the bus.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Contoh Causative Harian",
                    headers: vec!["Situasi", "Kalimat Alami"],
                    rows: vec![
                        vec!["Ganti anti-gores HP", "I got my screen protector replaced."],
                        vec!["Ganti oli motor", "I'm going to get my oil changed tomorrow."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I finally got my phone speaker cleaned at a local repair shop.",
                    phonetic: "ai fai-na-li got mai foun spii-ker kliind et e lou-kel ri-per shop",
                    id: "Akhirnya aku bersihin speaker HP-ku di tempat servis lokal.",
                    context: "'Got + benda + Verb 3' untuk jasa teknisi",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membahas Servis Motor",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "Your motorbike sounds way smoother now!",
                        id: "Suara motormu jauh lebih halus sekarang!",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Thanks! I got the engine tuned up and the oil changed yesterday.",
                        id: "Makasih! Kemarin aku servis mesin dan ganti olinya di bengkel.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I need to get my charger fix.",
                    right: "I need to get my charger fixed.",
                    reason: "Setelah 'get + benda', kata kerjanya harus Verb 3 ('fixed').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi: 'She went to the salon to get her hair ___.'",
                    options: vec!["trimmed", "trim", "trimming", "to trim"],
                    answer_index: 0,
                    explanation: "Pola causative selalu memakai Verb 3 ('trimmed').",
                },
            ],
        },
        Chapter {
            id: 28,
            part: "Bagian III • Struktur Kalimat Matang & Presisi Makna",
            number_label: "Bab 28",
            title: "Relative Clauses (Who, Which, That, Where, Whose)",
            subtitle: "Menyisipkan penjelasan tentang orang, benda, atau tempat di tengah kalimat tanpa memutus alur bicara.",
            level: "Menengah",
            read_minutes: 10,
            core_analogy: "Relative Clause seperti catatan kaki yang menempel mulus di belakang kata benda sehingga dua kalimat pendek menyatu elegan.",
            sections: vec![
                SectionBlock {
                    heading: "1. Memilih Kata Penyisip & Trik Menghapus 'That'",
                    paragraphs: vec![
                        "Gunakan kata penyisip yang tepat sesuai jenis kata benda di depannya:",
                    ],
                    bullets: vec![
                        "Who / That (Orang): 'The coworker who helped me is super kind.'",
                        "Which / That (Benda/Aplikasi): 'The app that I built runs offline.'",
                        "Where (Tempat): 'That's the cafe where we studied.'",
                        "Trik Ringkas: Jika setelah 'that/who' ada subjek baru, hapus saja → 'The burger [that] we ordered was huge.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Panduan Relative Pronouns",
                    headers: vec!["Kata", "Untuk", "Contoh"],
                    rows: vec![
                        vec!["who / that", "Orang", "People who speak daily improve fast."],
                        vec!["which / that", "Benda", "The book that you're reading has 50 chapters."],
                        vec!["where", "Tempat", "Semarang is the city where I live."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "The burger joint we tried last night serves the best mozzarella patty in town.",
                    phonetic: "dhe ber-ger joint wi traid last nait servz dhe best mot-sa-re-la pe-ti in taun",
                    id: "Kedai burger yang kita coba tadi malam menyajikan patty mozzarella terenak di kota.",
                    context: "Penghapusan 'that' setelah 'burger joint' untuk ritme natural",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Merekomendasikan Tempat Makan",
                lines: vec![
                    DialogueLine {
                        speaker: "Bima",
                        en: "Which stall sells that spicy chicken you mentioned?",
                        id: "Warung mana yang jual ayam pedas yang kamu sebutin tadi?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "It's the one that sits right next to the corner pharmacy.",
                        id: "Yang posisinya tepat di sebelah apotek pojokan itu.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "The customer which bought five packs was a tourist.",
                    right: "The customer who bought five packs was a tourist.",
                    reason: "Untuk manusia, gunakan 'who' atau 'that', jangan 'which'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih kata penyisip yang tepat: 'That's the boarding house ___ I stayed last year.'",
                    options: vec!["where", "who", "whose", "whom"],
                    answer_index: 0,
                    explanation: "Untuk merujuk pada lokasi/tempat ('boarding house'), gunakan 'where'.",
                },
            ],
        },
        Chapter {
            id: 29,
            part: "Bagian III • Struktur Kalimat Matang & Presisi Makna",
            number_label: "Bab 29",
            title: "Noun Clauses & Embedded Questions (Bertanya Super Sopan)",
            subtitle: "Memulai kalimat dengan 'What I love is...' serta menyisipkan pertanyaan sopan tanpa membalik kata bantu.",
            level: "Menengah - Mahir",
            read_minutes: 10,
            core_analogy: "Begitu sebuah pertanyaan dibungkus kalimat pembuka sopan ('Could you tell me...'), ia bukan lagi pertanyaan langsung—jadi urutan kata kerjanya kembali normal.",
            sections: vec![
                SectionBlock {
                    heading: "1. Urutan Normal dalam Pertanyaan Sisipan",
                    paragraphs: vec![
                        "Perhatikan perubahan urutan kata kerja berikut:",
                    ],
                    bullets: vec![
                        "Langsung: 'Where is the station?' → Sisipan sopan: 'Could you tell me where the station is?' (bukan 'where is the station').",
                        "Langsung: 'What time does it close?' → Sisipan: 'Do you know what time it closes?'",
                        "Penekanan opini: 'What I really like about this app is how fast it loads.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Pertanyaan Langsung vs Pertanyaan Sisipan Sopan",
                    headers: vec!["Langsung", "Sisipan Sopan (Urutan Normal)"],
                    rows: vec![
                        vec!["How much is this?", "Could you tell me how much this is?"],
                        vec!["Where did he go?", "I don't know where he went."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "What I appreciate most is when people explain things simply and honestly.",
                    phonetic: "wat ai e-pri-shi-eit moust iz wen pii-pel ik-splein thingz simp-li end o-nest-li",
                    id: "Hal yang paling aku hargai adalah saat orang menjelaskan sesuatu dengan sederhana dan jujur.",
                    context: "'What I appreciate most is...' untuk mengungkapkan nilai pribadi",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Bertanya Informasi dengan Sopan",
                lines: vec![
                    DialogueLine {
                        speaker: "Tourist",
                        en: "Excuse me, do you happen to know where the nearest ATM is?",
                        id: "Permisi, apakah Anda kebetulan tahu di mana ATM terdekat?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Sure! There's one right inside our store next to the entrance.",
                        id: "Tentu! Ada satu tepat di dalam toko kami di sebelah pintu masuk.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Can you tell me where is the restroom?",
                    right: "Can you tell me where the restroom is?",
                    reason: "Setelah 'Can you tell me', posisi 'is' berada di belakang subjek ('the restroom is').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih kalimat yang benar:",
                    options: vec!["I'm not sure what time does the bus arrive.", "I'm not sure what time the bus arrives.", "I'm not sure what time arrive the bus.", "I'm not sure is what time the bus arrives."],
                    answer_index: 1,
                    explanation: "Dalam klausa sisipan setelah 'I'm not sure', gunakan urutan normal 'the bus arrives'.",
                },
            ],
        },
        Chapter {
            id: 30,
            part: "Bagian III • Struktur Kalimat Matang & Presisi Makna",
            number_label: "Bab 30",
            title: "Reported Speech: Menyampaikan Ulang Pesan & Ucapan Orang Lain",
            subtitle: "Meneruskan pesan rekan kerja, atasan, atau teman ('He told me that...', 'She asked me to...') secara alami.",
            level: "Menengah - Mahir",
            read_minutes: 10,
            core_analogy: "Reported speech seperti meneruskan chat WhatsApp secara lisan: kata ganti berubah sudut pandang ('I' menjadi 'he/she') dan waktu mundur satu langkah.",
            sections: vec![
                SectionBlock {
                    heading: "1. Say vs Tell & Meneruskan Permintaan",
                    paragraphs: vec![
                        "Ingat perbedaan utama: 'Tell' wajib diikuti orangnya ('He told me...'), sedangkan 'Say' langsung ke isinya ('He said that...').",
                    ],
                    bullets: vec![
                        "Pernyataan: 'She said she was running five minutes late.' (Dia bilang dia telat lima menit.)",
                        "Perintah/Permintaan: 'The supervisor asked me to check the promo stock.'",
                        "Pertanyaan Ya/Tidak: 'He asked if we still had cold drinks.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Ucapan Langsung ke Laporan Lisan",
                    headers: vec!["Ucapan Asli", "Disampaikan Ulang"],
                    rows: vec![
                        vec!["'I'm busy right now.'", "He told me he was busy."],
                        vec!["'Please send the recap.'", "She asked me to send the recap."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "My coworker told me that the evening shift was super busy tonight.",
                    phonetic: "mai kou-wer-ker tould mi dhat dhi iiv-ning shift woz su-per bi-zi tu-nait",
                    id: "Rekan kerjaku bilang ke aku kalau shift malam ramai banget malam ini.",
                    context: "'Told me that...' untuk menyampaikan informasi dari rekan kerja",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Meneruskan Pesan Rekan Kerja",
                lines: vec![
                    DialogueLine {
                        speaker: "Dina",
                        en: "Did Raka say when he's coming in?",
                        id: "Raka bilang nggak jam berapa dia masuk?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yeah, he texted me and said he would be here by 2:45 PM.",
                        id: "Iya, dia nge-chat aku dan bilang dia bakal sampai sini jam 14.45.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "He said me that the system was down.",
                    right: "He told me that the system was down. / He said that the system was down.",
                    reason: "'Said' tidak boleh langsung diikuti objek orang ('me'); gunakan 'told me'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih kalimat yang benar:",
                    options: vec!["She told me to lock the back door.", "She said me to lock the back door.", "She told to lock the back door.", "She asked to me lock the door."],
                    answer_index: 0,
                    explanation: "'Tell + orang + to + Verb 1' ('told me to lock') adalah pola standar.",
                },
            ],
        },

        // =====================================================================
        // BAGIAN IV: PENGANDAIAN, NUANSA EMOSI & LOGIKA DEWASA (BAB 31 - BAB 38)
        // =====================================================================
        Chapter {
            id: 31,
            part: "Bagian IV • Pengandaian, Nuansa Emosi & Logika Dewasa",
            number_label: "Bab 31",
            title: "Zero & First Conditional: Fakta Umum & Rencana Bersyarat Nyata",
            subtitle: "Menyusun aturan logika ('If you tap here, it pays') dan rencana masa depan yang sangat mungkin terjadi.",
            level: "Menengah",
            read_minutes: 10,
            core_analogy: "Zero Conditional adalah hukum alam atau kode program (selalu terjadi setiap kali syarat terpenuhi); First Conditional adalah rencana realistis untuk masa depan.",
            sections: vec![
                SectionBlock {
                    heading: "1. Dua Pola Pengandaian Nyata",
                    paragraphs: vec![
                        "Jangan pernah menaruh 'will' di dalam klausa 'If':",
                    ],
                    bullets: vec![
                        "Zero Conditional (Fakta / Sistem): If + Present, Present → 'If you click a chapter, it loads instantly.'",
                        "First Conditional (Rencana Nyata): If + Present, will/can + V1 → 'If I finish early, I'll grab a burger.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Zero vs First Conditional",
                    headers: vec!["Tipe", "Struktur", "Contoh"],
                    rows: vec![
                        vec!["Zero (Umum)", "If + Present, Present", "If ice heats up, it melts."],
                        vec!["First (Rencana)", "If + Present, will + V1", "If it rains tonight, I'll stay in."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "If you practice speaking for 15 minutes every day, you'll notice huge progress.",
                    phonetic: "if yu prek-tis spii-king for fif-tiin mi-nits ev-ri dei, yul nou-tis hyuuj pro-gres",
                    id: "Kalau kamu latihan ngomong 15 menit tiap hari, kamu bakal lihat kemajuan besar.",
                    context: "First Conditional untuk hasil nyata dari kebiasaan",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Menyusun Rencana Cadangan",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "What if the burger place is packed when we get there?",
                        id: "Gimana kalau tempat burgernya penuh sesak pas kita sampai sana?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "If there are no tables available, we'll just order to go and eat at my place!",
                        id: "Kalau nggak ada meja kosong, kita bungkus aja terus makan di tempatku!",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "If I will have free time tonight, I will call you.",
                    right: "If I have free time tonight, I'll call you.",
                    reason: "Di dalam bagian 'If', gunakan Simple Present ('have'), bukan 'will have'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi: 'If the server ___ down, the app shows an offline message.'",
                    options: vec!["goes", "will go", "went", "going"],
                    answer_index: 0,
                    explanation: "Zero Conditional menggunakan Simple Present ('goes') di kedua bagian.",
                },
            ],
        },
        Chapter {
            id: 32,
            part: "Bagian IV • Pengandaian, Nuansa Emosi & Logika Dewasa",
            number_label: "Bab 32",
            title: "Second Conditional & I Wish: Berandai-andai Tentang Sekarang",
            subtitle: "Mengekspresikan khayalan yang bertentangan dengan kenyataan hari ini serta memberi saran empatik dengan 'If I were you'.",
            level: "Menengah - Mahir",
            read_minutes: 10,
            core_analogy: "Untuk memberi tahu otak pendengar bahwa kamu sedang berkhayal tentang hari ini, mundurkan kata kerjanya satu langkah ke bentuk lampau ('If I had a million dollars...').",
            sections: vec![
                SectionBlock {
                    heading: "1. Khayalan Kini & Jurus Saran 'If I Were You'",
                    paragraphs: vec![
                        "Gunakan 'were' untuk semua subjek di dalam khayalan:",
                    ],
                    bullets: vec![
                        "Khayalan: 'If I had 30 hours in a day, I would build five more apps.'",
                        "Saran Sahabat: 'If I were you, I'd back up that file right now.'",
                        "Harapan ('I wish'): 'I wish I lived closer to my workplace.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kenyataan vs Khayalan (Second Conditional)",
                    headers: vec!["Kenyataan Sekarang", "Khayalan / Harapan"],
                    rows: vec![
                        vec!["I don't have a high-end PC.", "If I had a high-end PC, I'd build 3D games."],
                        vec!["I'm not you.", "If I were you, I'd take that opportunity."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "If I were you, I'd start saving a small portion of every paycheck.",
                    phonetic: "if ai wer yu, aid start sei-ving e smol por-shon ov ev-ri pei-chek",
                    id: "Kalau aku jadi kamu, aku bakal mulai nyisihin sebagian kecil dari setiap gaji.",
                    context: "'If I were you, I'd...' terdengar suportif dan tidak menggurui",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Berbagi Saran Tentang Peralatan Kerja",
                lines: vec![
                    DialogueLine {
                        speaker: "Kevin",
                        en: "My phone storage is constantly full lately.",
                        id: "Penyimpanan HP-ku penuh terus akhir-akhir ini.",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "If I were you, I'd move old videos to cloud storage so your device runs faster.",
                        id: "Kalau aku jadi kamu, aku bakal pindahin video lama ke penyimpanan cloud biar perangkatmu jalan lebih kencang.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I wish I have more free time.",
                    right: "I wish I had more free time.",
                    reason: "Setelah 'I wish', kata kerja mundur ke Past Tense ('had').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih bentuk pengandaian yang tepat:",
                    options: vec!["If I were you, I would rest tonight.", "If I was you, I will rest tonight.", "If I am you, I would rest.", "If I were you, I rested."],
                    answer_index: 0,
                    explanation: "Pola baku saran pengandaian adalah 'If I were you, I would + Verb 1'.",
                },
            ],
        },
        Chapter {
            id: 33,
            part: "Bagian IV • Pengandaian, Nuansa Emosi & Logika Dewasa",
            number_label: "Bab 33",
            title: "Third Conditional & Penyesalan Masa Lalu (Should Have / Could Have)",
            subtitle: "Mengungkapkan penyesalan atau evaluasi masa lalu ('Seharusnya tadi aku...', 'Coba aja tadi aku ngecek ulang...').",
            level: "Mahir",
            read_minutes: 11,
            core_analogy: "Masa lalu tidak bisa diputar ulang, tetapi kamu bisa membayangkan skenario alternatifnya memakai mesin waktu paling mundur: 'had + Verb 3' dan 'should have + Verb 3'.",
            sections: vec![
                SectionBlock {
                    heading: "1. Should Have, Could Have & If Type 3",
                    paragraphs: vec![
                        "Dalam obrolan cepat, 'should have' sering diucapkan seperti 'shoulda':",
                    ],
                    bullets: vec![
                        "Should have + V3 (Seharusnya tadi...): 'I should have saved my code before closing the terminal!'",
                        "Shouldn't have + V3 (Seharusnya tadi tidak...): 'I shouldn't have drunk coffee at midnight.'",
                        "If + had + V3, would have + V3: 'If I had known you were hungry, I would have bought extra burgers!'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Evaluasi Masa Lalu",
                    headers: vec!["Ungkapan", "Arti", "Contoh"],
                    rows: vec![
                        vec!["should have + V3", "Seharusnya tadi (tapi tidak)", "I should have charged my power bank."],
                        vec!["could have + V3", "Sebenarnya tadi bisa saja", "We could have finished earlier."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Oh man, I should have double-checked the route handler before deploying!",
                    phonetic: "ou men, ai shud hav da-bel-chekt dhe ruut hend-ler bi-for di-ploi-ing",
                    id: "Aduh bro, harusnya tadi aku cek ulang route handler-nya sebelum men-deploy!",
                    context: "Penyesalan sehari-hari yang sangat natural",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Curhat Lupa Bawa Jas Hujan",
                lines: vec![
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Ugh, I got soaked on the way home! I definitely should have checked the weather forecast.",
                        id: "Duh, aku basah kuyup di jalan pulang! Aku beneran harusnya ngecek prakiraan cuaca tadi.",
                    },
                    DialogueLine {
                        speaker: "Rizal",
                        en: "If you had called me, I would have picked you up with an umbrella!",
                        id: "Coba aja tadi kamu telepon aku, aku pasti udah jemput kamu bawa payung!",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I should bring my charger earlier.",
                    right: "I should have brought my charger earlier.",
                    reason: "Karena kejadiannya sudah lewat tadi, gunakan 'should have + Verb 3'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Bagaimana mengatakan 'Seharusnya tadi aku tidur lebih awal'?",
                    options: vec!["I should have slept earlier.", "I should sleep earlier yesterday.", "I must slept earlier.", "I would sleep earlier yesterday."],
                    answer_index: 0,
                    explanation: "Penyesalan masa lalu memakai 'should have + Verb 3' ('slept').",
                },
            ],
        },
        Chapter {
            id: 34,
            part: "Bagian IV • Pengandaian, Nuansa Emosi & Logika Dewasa",
            number_label: "Bab 34",
            title: "Deduksi & Tebakan Cerdas (Must Be, Can't Be, Might Have Been)",
            subtitle: "Menarik kesimpulan logis berdasarkan bukti di depan mata seperti detektif sehari-hari.",
            level: "Menengah - Mahir",
            read_minutes: 10,
            core_analogy: "Ketika melihat lampu toko mati dan pintu tergembok, kamu tidak perlu bertanya—kamu langsung menyimpulkan: 'They must be closed!' (Pasti sudah tutup!).",
            sections: vec![
                SectionBlock {
                    heading: "1. Skala Keyakinan dari Bukti",
                    paragraphs: vec![
                        "Gunakan modal verbs ini untuk menebak situasi secara cerdas:",
                    ],
                    bullets: vec![
                        "Must be (95% yakin benar): 'You worked a double shift—you must be exhausted!'",
                        "Can't be (95% yakin mustahil): 'That can't be right—the math doesn't add up.'",
                        "Might / Could be (50% kemungkinan): 'He isn't replying; he might be driving.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Level Keyakinan Tebakan",
                    headers: vec!["Modal", "Keyakinan", "Contoh"],
                    rows: vec![
                        vec!["must be", "Hampir pasti iya", "The queue is huge—the food must be amazing!"],
                        vec!["can't be", "Mustahil / Nggak mungkin", "It's 2 AM; the mall can't be open."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "His phone went straight to voicemail—his battery must have died.",
                    phonetic: "hiz foun went streit tu vois-meil—hiz be-te-ri mast hav daid",
                    id: "Teleponnya langsung masuk pesan suara—baterainya pasti udah mati.",
                    context: "'Must have + Verb 3' untuk kesimpulan logis tentang kejadian barusan",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Menebak Situasi di Jalan",
                lines: vec![
                    DialogueLine {
                        speaker: "Bima",
                        en: "Look at all those cars stopped ahead. There must be road construction.",
                        id: "Lihat semua mobil yang berhenti di depan itu. Pasti ada perbaikan jalan.",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yeah, let's take the side street—it might be way faster.",
                        id: "Iya, lewat jalan samping aja—mungkin jauh lebih cepat.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "He didn't eat all day, so he can be hungry.",
                    right: "He hasn't eaten all day, so he must be starving!",
                    reason: "Untuk kesimpulan logis yang kuat, gunakan 'must be', bukan 'can be'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Kamu melihat lampu rumah temanmu gelap gulita jam 1 pagi. Kesimpulan paling alami:",
                    options: vec!["They must be asleep.", "They mustn't be asleep.", "They can't sleep yesterday.", "They should asleep."],
                    answer_index: 0,
                    explanation: "'Must be' menyatakan deduksi logis dari bukti visual.",
                },
            ],
        },
        Chapter {
            id: 35,
            part: "Bagian IV • Pengandaian, Nuansa Emosi & Logika Dewasa",
            number_label: "Bab 35",
            title: "Question Tags & Echo Questions: Menjaga Obrolan Tetap Hidup",
            subtitle: "Memancing persetujuan lawan bicara ('..., isn't it?', '..., right?') serta merespons cerita teman dengan antusias.",
            level: "Menengah",
            read_minutes: 9,
            core_analogy: "Question tag seperti umpan kecil di ujung kalimat ('Enak banget ya, kan?') agar lawan bicara ikut nimbrung dalam obrolan.",
            sections: vec![
                SectionBlock {
                    heading: "1. Aturan Kutub Berlawanan & Jurus Aman ', right?'",
                    paragraphs: vec![
                        "Jika kalimat depan positif, ekornya negatif—dan sebaliknya:",
                    ],
                    bullets: vec![
                        "Positif → Negatif: 'This burger is juicy, isn't it?' / 'You live in Semarang, don't you?'",
                        "Negatif → Positif: 'You haven't clocked out yet, have you?'",
                        "Jurus Aman Percakapan Santai: Cukup tempelkan ', right?' di ujung kalimat apa pun → 'You're heading home now, right?'",
                        "Echo Questions (Reaksi tertarik): 'I built an app on my phone.' → 'Did you really?! That's awesome!'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Pola Question Tags",
                    headers: vec!["Kalimat Utama", "Question Tag"],
                    rows: vec![
                        vec!["It's super humid today,", "isn't it?"],
                        vec!["You like spicy food,", "don't you?"],
                        vec!["She didn't forget the keys,", "did she?"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "The new UI looks super clean on mobile, doesn't it?",
                    phonetic: "dhe nyu yu-ai luks su-per kliin on mo-bail, da-zent it",
                    id: "Tampilan UI barunya kelihatan bersih banget di HP, iya kan?",
                    context: "Memancing persetujuan lawan bicara dengan ramah",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Obrolan Ringan Antar Rekan",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "We have a big weekend promo starting tomorrow, don't we?",
                        id: "Kita ada promo besar akhir pekan mulai besok, iya kan?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yep, we sure do! I already printed the price tags.",
                        id: "Yap, bener banget! Aku udah nyetak label harganya kok.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "You are tired today, isn't it?",
                    right: "You're tired today, aren't you? / right?",
                    reason: "Subjek 'You' menggunakan 'aren't you', bukan 'isn't it'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi question tag: 'He works the morning shift, ___?'",
                    options: vec!["doesn't he", "isn't he", "don't he", "did he"],
                    answer_index: 0,
                    explanation: "Kalimat positif Simple Present dengan subjek 'He' berpasangan dengan 'doesn't he'.",
                },
            ],
        },
        Chapter {
            id: 36,
            part: "Bagian IV • Pengandaian, Nuansa Emosi & Logika Dewasa",
            number_label: "Bab 36",
            title: "Phrasal Verbs Esensial I: Aktivitas Harian & Pemisahan Objek",
            subtitle: "Menguasai gabungan kata kerja harian ('wake up, put on, take off, turn off, pick up, run out of') serta aturan posisi kata ganti.",
            level: "Menengah",
            read_minutes: 10,
            core_analogy: "Jika objek phrasal verb sudah disingkat menjadi 'it' atau 'them', kata ganti itu WAJIB diselipkan di tengah ('Turn it off', bukan 'Turn off it').",
            sections: vec![
                SectionBlock {
                    heading: "1. Phrasal Verbs Rutinitas Sehari-hari",
                    paragraphs: vec![
                        "Gunakan kombinasi kata kerja berikut agar bicaramu terasa alami:",
                    ],
                    bullets: vec![
                        "Put on (memakai pakaian/aksesoris) ↔ Take off (melepas): 'Put your jacket on, it's chilly.'",
                        "Turn on / Turn off (menyalakan / mematikan alat): 'Don't forget to turn it off.'",
                        "Clean up / Tidy up (merapikan): 'Let's clean up the counter before closing.'",
                        "Run out of (kehabisan): 'We ran out of thermal paper.'",
                        "Pick up (menjemput / mengambil): 'I'll pick you up at 7.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Aturan Posisi Objek Kata Ganti",
                    headers: vec!["Objek Benda (Bebas)", "Objek Kata Ganti (Wajib di Tengah)"],
                    rows: vec![
                        vec!["Turn off the fan / Turn the fan off", "Turn it off (❌ Turn off it)"],
                        vec!["Pick up the boxes / Pick the boxes up", "Pick them up (❌ Pick up them)"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "We just ran out of cold iced tea, so I'm restocking the chiller right now.",
                    phonetic: "wi jast ren aut ov kould aist ti, so aim ri-sto-king dhe chi-ler rait nau",
                    id: "Kita baru aja kehabisan es teh dingin, jadi aku lagi ngisi ulang chiller-nya sekarang.",
                    context: "'Run out of' = kehabisan stok",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Menutup Toko & Membereskan Barang",
                lines: vec![
                    DialogueLine {
                        speaker: "Supervisor",
                        en: "Did you already turn off the back lights?",
                        id: "Kamu udah matiin lampu belakang belum?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yes, I just turned them off a minute ago!",
                        id: "Udah, baru aja aku matiin semenit lalu!",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Please write down it in your notebook.",
                    right: "Please write it down in your notebook.",
                    reason: "Kata ganti 'it' wajib diletakkan di tengah ('write it down').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih susunan yang benar:",
                    options: vec!["Put your shoes on / Put them on", "Put on them", "Put shoes on them", "On put them"],
                    answer_index: 0,
                    explanation: "Kata ganti 'them' diselipkan di antara 'put' dan 'on'.",
                },
            ],
        },
        Chapter {
            id: 37,
            part: "Bagian IV • Pengandaian, Nuansa Emosi & Logika Dewasa",
            number_label: "Bab 37",
            title: "Phrasal Verbs Esensial II: Pemecahan Masalah, Kerja & Sosial",
            subtitle: "Ungkapan favorit penutur asli untuk debugging, kerja tim, dan pertemanan ('figure out, back up, end up, catch up').",
            level: "Menengah - Mahir",
            read_minutes: 10,
            core_analogy: "Penutur asli selalu memilih 'figure out' daripada 'solve' atau 'comprehend' dalam obrolan biasa karena terasa jauh lebih membumi.",
            sections: vec![
                SectionBlock {
                    heading: "1. Phrasal Verbs Kerja & Obrolan Sosial",
                    paragraphs: vec![
                        "Pelajari makna kontekstual dari 7 frasa wajib ini:",
                    ],
                    bullets: vec![
                        "Figure out = menemukan solusi / memahami: 'I finally figured out why the API failed.'",
                        "Look into = menyelidiki / mengecek: 'Let me look into that issue for you.'",
                        "Back up = mencadangkan file / mendukung teman: 'Always back your code up.'",
                        "End up + Verb-ing = akhirnya malah: 'I ended up coding until 1 AM.'",
                        "Catch up = mengejar ketertinggalan cerita/kerja: 'Let's grab coffee and catch up!'",
                        "Look forward to + Verb-ing = menantikan: 'I'm looking forward to the weekend.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Dari Kata Formal ke Phrasal Verb Natural",
                    headers: vec!["Kata Formal", "Phrasal Verb Alami", "Contoh"],
                    rows: vec![
                        vec!["solve / understand", "figure out", "I can't figure this bug out."],
                        vec!["investigate", "look into", "I'll look into the stock discrepancy."],
                        vec!["postpone", "put off", "Don't put off studying until tomorrow."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I planned to sleep at ten, but I ended up adding five more chapters to the app!",
                    phonetic: "ai plend tu sliip et ten, bat ai en-ded ap e-ding faiv mor chep-terz tu dhi ep",
                    id: "Tadinya rencana tidur jam sepuluh, eh akhirnya malah nambahin lima bab lagi ke aplikasinya!",
                    context: "'End up + Verb-ing' untuk hasil akhir yang tidak direncanakan",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Berhasil Memecahkan Masalah Teknis",
                lines: vec![
                    DialogueLine {
                        speaker: "Kevin",
                        en: "Did you figure out why the deploy was slow?",
                        id: "Kamu udah nemu belum kenapa deploy-nya lambat?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yeah! I looked into the build logs and removed an unused dependency.",
                        id: "Udah! Aku cek log build-nya dan hapus dependensi yang nggak kepake.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I look forward to hear from you.",
                    right: "I look forward to hearing from you.",
                    reason: "'To' dalam 'look forward to' adalah preposisi, sehingga diikuti Verb-ing.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Apa arti 'We haven't met in months—let's catch up soon!'?",
                    options: vec!["Ayo kita lari kejar-kejaran.", "Ayo kita ketemuan dan bertukar kabar terbaru!", "Ayo kita akhiri pertemanan ini.", "Ayo kita tangkap pencuri."],
                    answer_index: 1,
                    explanation: "'Catch up' dalam konteks sosial berarti saling berbagi cerita setelah lama tidak bertemu.",
                },
            ],
        },
        Chapter {
            id: 38,
            part: "Bagian IV • Pengandaian, Nuansa Emosi & Logika Dewasa",
            number_label: "Bab 38",
            title: "Idiom & Slang Sehari-hari yang Dipakai Manusia Modern",
            subtitle: "Memahami ungkapan populer di film, YouTube, dan obrolan sehari-hari seperti 'piece of cake', 'call it a day', dan 'hit the sack'.",
            level: "Menengah - Mahir",
            read_minutes: 10,
            core_analogy: "Idiom tidak bisa diterjemahkan kata per kata—sama seperti 'banting tulang' di Indonesia bukan berarti memukul tulang beneran.",
            sections: vec![
                SectionBlock {
                    heading: "1. Sepuluh Idiom Harian Paling Berguna",
                    paragraphs: vec![
                        "Gunakan idiom-idiom ringan ini untuk membuat bahasa Inggrismu terasa luwes:",
                    ],
                    bullets: vec![
                        "Piece of cake = gampang banget.",
                        "Get the hang of it = mulai paham polanya / terbiasa.",
                        "Call it a day = menyudahi pekerjaan hari ini.",
                        "Hit the sack = pergi tidur.",
                        "Break the bank = menguras tabungan / terlalu mahal.",
                        "On the same page = sepaham / satu frekuensi.",
                        "No big deal = santai aja / bukan masalah besar.",
                        "Under the weather = kurang enak badan / meriang.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kamus Idiom Percakapan",
                    headers: vec!["Idiom", "Makna Sebenarnya", "Contoh"],
                    rows: vec![
                        vec!["Piece of cake", "Sangat mudah", "Once you learn the basics, it's a piece of cake."],
                        vec!["Call it a day", "Sudahi kerja hari ini", "It's 11 PM—let's call it a day!"],
                        vec!["Break the bank", "Terlalu mahal", "Good food doesn't have to break the bank."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Rust felt tricky at first, but once I got the hang of it, building APIs became a piece of cake.",
                    phonetic: "rast felt tri-ki et ferst, bat wans ai got dhe heng ov it, bil-ding ei-pi-aiz bi-keim e piis ov keik",
                    id: "Rust terasa ribet di awal, tapi begitu aku paham polanya, bikin API jadi gampang banget.",
                    context: "Menggabungkan dua idiom alami secara mulus",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Menyudahi Proyek Malam Hari",
                lines: vec![
                    DialogueLine {
                        speaker: "Bima",
                        en: "Are you still working on that chapter?",
                        id: "Kamu masih ngerjain bab itu?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Just finished! Let's call it a day—I'm gonna hit the sack now.",
                        id: "Baru kelar! Ayo udahan hari ini—aku mau langsung tidur sekarang.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "This exam was a piece of bread.",
                    right: "This exam was a piece of cake.",
                    reason: "Idiom bakunya memakai 'cake' ('piece of cake'), bukan 'bread'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Jika temanmu berkata 'I'm feeling a bit under the weather today', artinya dia:",
                    options: vec!["Sedang berdiri di bawah hujan.", "Sedang kurang enak badan / meriang.", "Sedang menonton ramalan cuaca.", "Sedang sangat bersemangat."],
                    answer_index: 1,
                    explanation: "'Under the weather' adalah idiom umum untuk kondisi tubuh yang kurang fit atau meriang.",
                },
            ],
        },

        // =====================================================================
        // BAGIAN V: PERCAKAPAN SITUASIONAL DUNIA NYATA (BAB 39 - BAB 46)
        // =====================================================================
        Chapter {
            id: 39,
            part: "Bagian V • Percakapan Situasional Dunia Nyata",
            number_label: "Bab 39",
            title: "Di Restoran, Kafe & Street Food: Memesan, Kustomisasi & Bayar",
            subtitle: "Memesan burger, piza, atau kopi sesuai seleramu ('extra cheese', 'sauce on the side', 'for here or to go') dengan percaya diri.",
            level: "Semua Level",
            read_minutes: 11,
            core_analogy: "Di restoran internasional, kamu adalah bos atas pesananmu sendiri—gunakan 'Could I get...' dan 'on the side' untuk kustomisasi tanpa ragu.",
            sections: vec![
                SectionBlock {
                    heading: "1. Kosakata Emas Memesan Makanan & Minuman",
                    paragraphs: vec![
                        "Hafalkan frasa kasir dan kustomisasi menu berikut:",
                    ],
                    bullets: vec![
                        "Makan di tempat vs Bungkus: 'For here, please.' vs 'To go, please.'",
                        "Tambah / Kurangi bahan: 'Could I get extra mozzarella cheese?' / 'No onions, please.' / 'Go easy on the chili sauce.'",
                        "Saus terpisah: 'Put the spicy sauce on the side, please.'",
                        "Minta rekomendasi: 'What's your bestseller here?'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Frasa Wajib di Kasir Restoran",
                    headers: vec!["Frasa", "Arti"],
                    rows: vec![
                        vec!["For here or to go?", "Makan di sini atau dibungkus?"],
                        vec!["On the side", "Saus/pelengkap disajikan terpisah"],
                        vec!["No ice / Less sugar", "Tanpa es / Sedikit gula"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Could I get a double beef burger with melted mozzarella, and put the chili sauce on the side?",
                    phonetic: "kud ai get e da-bel biif ber-ger with mel-ted mot-sa-re-la, end put dhe chi-li sos on dhe said",
                    id: "Boleh saya pesan burger daging ganda pakai keju mozzarella lumer, dan saus pedasnya dipisah?",
                    context: "Pemesanan burger lengkap dan natural",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Memesan di Kedai Burger & Piza",
                lines: vec![
                    DialogueLine {
                        speaker: "Cashier",
                        en: "Hi! Welcome in. Will that be for here or to go?",
                        id: "Hai! Selamat datang. Makan di sini atau dibungkus?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "For here, please! I'd like one mozzarella burger combo and an iced lemon tea with less sugar.",
                        id: "Makan di sini! Saya pesan satu paket burger mozzarella dan es teh lemon sedikit gula.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Give me burger without onion.",
                    right: "Could I get the burger with no onions, please?",
                    reason: "Menggunakan 'Could I get... please?' terdengar jauh lebih sopan daripada perintah 'Give me'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Jika kamu ingin membawa pulang pesananmu, kamu menjawab pertanyaan 'For here or to go?' dengan:",
                    options: vec!["To go, please!", "Go away, please!", "Bring home, please!", "Outside eat, please!"],
                    answer_index: 0,
                    explanation: "'To go, please!' adalah ungkapan standar untuk pesanan dibungkus.",
                },
            ],
        },
        Chapter {
            id: 40,
            part: "Bagian V • Percakapan Situasional Dunia Nyata",
            number_label: "Bab 40",
            title: "Di Toko Ritel & Kasir: Melayani Pelanggan, Promo & Pembayaran",
            subtitle: "Panduan praktis melayani pembeli asing, menjelaskan promo beli 2 gratis 1, mengecek stok kosong, serta transaksi QRIS/kartu.",
            level: "Semua Level",
            read_minutes: 11,
            core_analogy: "Pelanggan tidak mencari tata bahasa sempurna—mereka menghargai senyuman, arahan rak yang jelas, dan info promo yang jujur.",
            sections: vec![
                SectionBlock {
                    heading: "1. Alur Pelayanan Toko dari Pintu Masuk ke Kasir",
                    paragraphs: vec![
                        "Gunakan kalimat siap pakai ini saat bertugas di toko ritel:",
                    ],
                    bullets: vec![
                        "Menyapa: 'Hi there! Welcome in. Let me know if you need help finding anything.'",
                        "Menunjuk rak: 'Snacks are on aisle two, and cold drinks are in the chiller at the back.'",
                        "Info promo: 'Just a heads-up, this brand is buy two, get one free today!'",
                        "Stok habis: 'Sorry, we're out of stock on that item right now.'",
                        "Pembayaran: 'Would you like to pay with cash, card, or QRIS? Here's your receipt!'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kosakata Operasional Ritel",
                    headers: vec!["Istilah", "Arti"],
                    rows: vec![
                        vec!["Aisle", "Lorong rak toko"],
                        vec!["Out of stock", "Stok sedang habis"],
                        vec!["Receipt", "Struk belanja"],
                        vec!["Smaller bills", "Uang pecahan kecil"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Just so you know, if you grab one more bottle, you get the promo discount!",
                    phonetic: "jast so yu nou, if yu greb wan mor bo-tel, yu get dhe pro-mo dis-kaunt",
                    id: "Sekadar info ya, kalau Anda ambil satu botol lagi, Anda dapat diskon promonya!",
                    context: "Membantu pelanggan mendapatkan promo dengan ramah",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membantu Pembeli di Kasir Minimarket",
                lines: vec![
                    DialogueLine {
                        speaker: "Tourist",
                        en: "Hi! Can I pay by scanning QRIS here?",
                        id: "Hai! Bisa bayar pakai scan QRIS di sini?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yes, of course! Your total is thirty-two thousand rupiah—just scan the code on the screen.",
                        id: "Ya, tentu! Totalnya tiga puluh dua ribu rupiah—tinggal scan kodenya di layar.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Never mind! (saat membalas ucapan terima kasih pelanggan)",
                    right: "No worries at all! Have a great day!",
                    reason: "'Never mind' artinya 'Lupakan saja', bukan 'Sama-sama'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Bagaimana mengatakan 'Maaf, barang itu stoknya sedang habis'?",
                    options: vec!["Sorry, we're out of stock on that item.", "Sorry, our stock is dead.", "Sorry, nothing item here.", "Sorry, we close the item."],
                    answer_index: 0,
                    explanation: "'Out of stock' adalah istilah baku untuk stok barang yang habis.",
                },
            ],
        },
        Chapter {
            id: 41,
            part: "Bagian V • Percakapan Situasional Dunia Nyata",
            number_label: "Bab 41",
            title: "Transportasi, Arah Jalan & Perjalanan (Stasiun, Bandara, Ojol)",
            subtitle: "Bertanya arah jalan, memastikan titik jemput driver, serta memahami pengumuman keberangkatan di stasiun dan bandara.",
            level: "Semua Level",
            read_minutes: 10,
            core_analogy: "Memberi arah jalan cukup memakai empat kompas sederhana: go straight (lurus), turn left (belok kiri), turn right (belok kanan), dan across from (di seberang).",
            sections: vec![
                SectionBlock {
                    heading: "1. Kompas Arah & Koordinasi Titik Jemput",
                    paragraphs: vec![
                        "Gunakan panduan ringkas ini saat menunjukkan jalan atau memesan transportasi:",
                    ],
                    bullets: vec![
                        "Arah dasar: 'Go straight ahead for two blocks, then turn left at the traffic light.'",
                        "Patokan lokasi: 'It's right next to the bank / across from the gas station.'",
                        "Titik jemput ojol: 'I'm waiting right in front of the main entrance.'",
                        "Waktu tempuh: 'How long does it take to get to the airport from here?'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Istilah Transportasi & Rute",
                    headers: vec!["Frasa", "Arti"],
                    rows: vec![
                        vec!["Go straight ahead", "Jalan lurus terus"],
                        vec!["Across from", "Di seberang jalan dari"],
                        vec!["Rush-hour traffic", "Macet jam berangkat/pulang kerja"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Go straight down this road, and you'll see the station on your right.",
                    phonetic: "gou streit daun dhis roud, end yul sii dhe stei-shon on yor rait",
                    id: "Jalan lurus terus mengikuti jalan ini, nanti kamu bakal lihat stasiunnya di sebelah kananmu.",
                    context: "Memberi petunjuk arah yang jelas dan runtut",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Menunjukkan Arah ke Stasiun Terdekat",
                lines: vec![
                    DialogueLine {
                        speaker: "Traveler",
                        en: "Excuse me, how far is it to the main train station from here?",
                        id: "Permisi, seberapa jauh ke stasiun kereta utama dari sini?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "It's about a ten-minute ride by motorbike—just go straight down this street and turn right at the intersection.",
                        id: "Sekitar sepuluh menit naik motor—lurus aja ikutin jalan ini lalu belok kanan di persimpangan.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Turn left in the intersection.",
                    right: "Turn left at the intersection.",
                    reason: "Titik persimpangan spesifik menggunakan preposisi 'at'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Apa arti 'It's across from the minimarket'?",
                    options: vec!["Lokasinya di seberang minimarket.", "Lokasinya di dalam minimarket.", "Lokasinya di belakang minimarket.", "Lokasinya di atas minimarket."],
                    answer_index: 0,
                    explanation: "'Across from' berarti berada di seberang jalan.",
                },
            ],
        },
        Chapter {
            id: 42,
            part: "Bagian V • Percakapan Situasional Dunia Nyata",
            number_label: "Bab 42",
            title: "Kesehatan, Apotek & Kondisi Tubuh (Gejala & Aturan Obat)",
            subtitle: "Menjelaskan keluhan kesehatan seperti pusing, radang tenggorokan, demam, atau alergi kepada dokter dan apoteker.",
            level: "Menengah",
            read_minutes: 10,
            core_analogy: "Gunakan pola 'I have a + nama sakit' (I have a headache) atau 'My + bagian tubuh + hurts' (My throat hurts) untuk menjelaskan keluhan dalam hitungan detik.",
            sections: vec![
                SectionBlock {
                    heading: "1. Kosakata Gejala Harian & Beli Obat di Apotek",
                    paragraphs: vec![
                        "Jangan pernah menerjemahkan 'masuk angin' kata per kata—jelaskan gejalanya secara konkret:",
                    ],
                    bullets: vec![
                        "Gejala umum: headache (sakit kepala), stomachache (sakit perut), sore throat (radang tenggorokan), runny / stuffy nose (pilek / hidung tersumbat), fever (demam), cough (batuk), dizzy (pusing berputar).",
                        "Di apotek: 'Do you have anything for a sore throat?' / 'Should I take this before or after meals?'",
                        "Alergi: 'I'm allergic to seafood / dust.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Keluhan Kesehatan Sehari-hari",
                    headers: vec!["Gejala", "Arti", "Contoh"],
                    rows: vec![
                        vec!["Sore throat", "Sakit tenggorokan", "I have a really bad sore throat."],
                        vec!["Stuffy nose", "Hidung tersumbat", "My nose is stuffy because of the cold."],
                        vec!["After meals", "Sesudah makan", "Take one tablet twice a day after meals."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I've had a mild headache and a stuffy nose since yesterday morning.",
                    phonetic: "aiv hed e maild he-deik end e sta-fi nouz sins yes-ter-dei mor-ning",
                    id: "Aku sakit kepala ringan dan hidung tersumbat sejak kemarin pagi.",
                    context: "Menjelaskan durasi gejala dengan Present Perfect",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membeli Obat di Apotek",
                lines: vec![
                    DialogueLine {
                        speaker: "Pharmacist",
                        en: "Hi there, how can I help you today?",
                        id: "Hai, ada yang bisa saya bantu hari ini?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Hi! Do you have lozenges or medicine for a sore throat? Also, does it cause drowsiness?",
                        id: "Hai! Apakah ada permen pelega atau obat buat sakit tenggorokan? Terus, bikin ngantuk nggak?",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "My body is not delicious today.",
                    right: "I'm not feeling well today.",
                    reason: "'Not feeling well' adalah ungkapan alami untuk kondisi tubuh yang tidak enak.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Bagaimana menanyakan apakah obat membuat mengantuk?",
                    options: vec!["Does this medicine cause drowsiness?", "Is this medicine sleepy?", "Does this medicine make sleep?", "Can I sleep medicine?"],
                    answer_index: 0,
                    explanation: "'Cause drowsiness' (menyebabkan kantuk) adalah istilah standar di apotek.",
                },
            ],
        },
        Chapter {
            id: 43,
            part: "Bagian V • Percakapan Situasional Dunia Nyata",
            number_label: "Bab 43",
            title: "Dunia Teknologi, Coding & Troubleshooting dalam Bahasa Inggris",
            subtitle: "Membaca dokumentasi resmi, memahami pesan error kompiler, serta berdiskusi soal bug, API, dan deployment dengan lancar.",
            level: "Menengah - Mahir",
            read_minutes: 11,
            core_analogy: "Bahasa Inggris adalah bahasa ibu pemrograman—menguasai 15 istilah teknis ini membuatmu paham 90% pesan error tanpa panik.",
            sections: vec![
                SectionBlock {
                    heading: "1. Kosakata Coding, Bug & Deployment Harian",
                    paragraphs: vec![
                        "Gunakan istilah ini saat menulis catatan commit Git atau berdiskusi dengan developer lain:",
                    ],
                    bullets: vec![
                        "Reproduce a bug = memicu ulang error untuk mengecek penyebabnya.",
                        "Push / Pull / Merge = mengirim kode ke GitHub / menarik pembaruan / menggabungkan cabang.",
                        "Deploy / Build = menayangkan aplikasi ke server / mengompilasi kode.",
                        "Out of memory / Crash = kehabisan RAM / aplikasi tertutup paksa.",
                        "Latency / Lag = jeda respons lambat.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Istilah Teknis & Cara Menggunakannya",
                    headers: vec!["Istilah", "Arti Praktis", "Contoh Kalimat"],
                    rows: vec![
                        vec!["Compile", "Mengompilasi kode", "The Rust server compiled with zero warnings."],
                        vec!["Endpoint", "Titik rute API", "The /search endpoint returns JSON results."],
                        vec!["Dependency", "Pustaka tambahan", "Removing heavy dependencies speeds up builds."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I stripped out heavy dependencies so the binary compiles smoothly on Android.",
                    phonetic: "ai stript aut he-vi di-pen-den-siz so dhe bai-ne-ri kom-pailz smuuth-li on en-droid",
                    id: "Aku memangkas dependensi berat supaya binary-nya terkompilasi mulus di Android.",
                    context: "Menjelaskan optimasi teknis dengan jelas",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Berdiskusi Soal Performa Server",
                lines: vec![
                    DialogueLine {
                        speaker: "Kevin",
                        en: "Why did the previous deployment time out?",
                        id: "Kenapa deployment sebelumnya kena time out?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Because the build step was compiling too many crates from scratch. Now it's super lightweight!",
                        id: "Karena langkah build-nya ngompilasi terlalu banyak crate dari nol. Sekarang udah ringan banget!",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "The code has many errors syntax.",
                    right: "The code has a few syntax errors.",
                    reason: "Kata penjelas ('syntax') diletakkan di depan kata benda ('errors').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Apa arti frasa 'The build succeeded with zero warnings'?",
                    options: vec!["Proses kompilasi berhasil tanpa satu pun peringatan.", "Proses kompilasi gagal total.", "Aplikasi kekurangan memori.", "Kode belum disimpan."],
                    answer_index: 0,
                    explanation: "'Succeeded with zero warnings' berarti build selesai sempurna tanpa peringatan.",
                },
            ],
        },
        Chapter {
            id: 44,
            part: "Bagian V • Percakapan Situasional Dunia Nyata",
            number_label: "Bab 44",
            title: "Dunia Kerja, Wawancara Singkat & Komunikasi Profesional",
            subtitle: "Memperkenalkan diri dan keahlianmu dengan percaya diri, mengirim pesan update kerja, serta meminta izin secara sopan.",
            level: "Menengah",
            read_minutes: 11,
            core_analogy: "Komunikasi profesional yang baik bukan memakai kata-kata rumit, melainkan jelas, menghargai waktu orang lain, dan fokus pada solusi.",
            sections: vec![
                SectionBlock {
                    heading: "1. Perkenalan Diri & Etika Pesan Kerja",
                    paragraphs: vec![
                        "Gunakan kerangka ringkas ini saat wawancara atau berkenalan secara profesional:",
                    ],
                    bullets: vec![
                        "Perkenalan diri: 'Hi, I'm Haikal. Currently, I work in retail operations while building web applications in my spare time.'",
                        "Menonjolkan kekuatan: 'I'm a fast learner, detail-oriented, and comfortable solving technical problems independently.'",
                        "Minta izin / tukar shift: 'Would it be possible to swap my shift this Friday?'",
                        "Update progres: 'Just a quick update—the inventory recap is done and ready for review.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Chat Santai vs Chat Profesional",
                    headers: vec!["Terlalu Kasual", "Profesional & Hangat"],
                    rows: vec![
                        vec!["Send me the file now.", "Could you please share the file when you have a moment?"],
                        vec!["I can't come tomorrow.", "I won't be able to make it in tomorrow due to a family matter."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I enjoy learning new tools on my own and turning ideas into working products.",
                    phonetic: "ai en-joi ler-ning nyu tuulz on mai oun end ter-ning ai-di-az in-tu wer-king pro-dakts",
                    id: "Aku senang mempelajari alat baru secara mandiri dan mengubah ide menjadi produk yang berjalan nyata.",
                    context: "Kalimat kuat untuk wawancara kerja atau portofolio",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Pertanyaan Wawancara Singkat",
                lines: vec![
                    DialogueLine {
                        speaker: "Interviewer",
                        en: "What would you say is your biggest strength?",
                        id: "Menurutmu apa kekuatan terbesarmu?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I'd say consistency and problem-solving—even with limited tools, I always find a way to get things done.",
                        id: "Menurutku konsistensi dan pemecahan masalah—meski dengan alat terbatas, aku selalu nemu cara buat nyelesain pekerjaan.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I am a hardworker person.",
                    right: "I'm a hard worker. / I'm very hardworking.",
                    reason: "'Hard worker' adalah kata benda (tanpa 'person'), atau gunakan kata sifat 'hardworking'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah kalimat yang paling tepat untuk memberi kabar progres kerja?",
                    options: vec!["Just a quick update—the report is ready.", "Hey, look report finish.", "I am finish report now.", "Update quick report ready."],
                    answer_index: 0,
                    explanation: "'Just a quick update...' adalah pembuka profesional yang sopan dan ringkas.",
                },
            ],
        },
        Chapter {
            id: 45,
            part: "Bagian V • Percakapan Situasional Dunia Nyata",
            number_label: "Bab 45",
            title: "Uang, Tabungan, Anggaran & Obrolan Finansial Dasar",
            subtitle: "Kosakata pengelolaan uang sehari-hari ('budget, emergency fund, split the bill, save up, expenses') untuk obrolan dewasa.",
            level: "Menengah",
            read_minutes: 10,
            core_analogy: "Menguasai kosakata finansial membantumu membaca berita ekonomi, aplikasi investasi, dan mengatur pengeluaran bulanan dengan rapi.",
            sections: vec![
                SectionBlock {
                    heading: "1. Kosakata Keuangan Harian & Investasi Dasar",
                    paragraphs: vec![
                        "Gunakan istilah-istilah ini saat membicarakan anggaran dan tabungan:",
                    ],
                    bullets: vec![
                        "Income (pemasukan) vs Expenses (pengeluaran) | Savings (tabungan).",
                        "Emergency fund (dana darurat) | Monthly budget (anggaran bulanan).",
                        "Save up for... (menabung khusus untuk...): 'I'm saving up for a new laptop.'",
                        "Split the bill (patungan bayar tagihan): 'Let's split the bill equally!'",
                        "Long-term investment (investasi jangka panjang) | Portfolio (portofolio aset).",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Istilah Uang & Transaksi",
                    headers: vec!["Istilah", "Arti"],
                    rows: vec![
                        vec!["Split the bill", "Patungan membayar tagihan"],
                        vec!["Save up", "Menabung untuk tujuan tertentu"],
                        vec!["Track expenses", "Mencatat pengeluaran"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Tracking daily expenses helps me stick to my monthly budget and build an emergency fund.",
                    phonetic: "tre-king dei-li ik-spen-siz helps mi stik tu mai manth-li ba-jet end bild an i-mer-jen-si fand",
                    id: "Mencatat pengeluaran harian membantuku patuh pada anggaran bulanan dan membangun dana darurat.",
                    context: "Kosakata pengelolaan keuangan pribadi yang rapi",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membayar Makanan Bersama Teman",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "How much do I owe you for my burger and drink?",
                        id: "Aku utang berapa ke kamu buat burger dan minumanku?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "It's forty-five thousand—just transfer it whenever you get a chance!",
                        id: "Empat puluh lima ribu—transfer aja kapan sempat!",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I want to economy my money this month.",
                    right: "I want to save money / cut back on spending this month.",
                    reason: "'Economy' adalah kata benda; untuk berhemat gunakan 'save money' atau 'cut back on spending'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Apa arti frasa 'Let's split the bill'?",
                    options: vec!["Ayo kita merobek struknya.", "Ayo kita patungan bayar tagihannya.", "Ayo kita minta diskon.", "Biar saya yang bayar semua."],
                    answer_index: 1,
                    explanation: "'Split the bill' berarti membagi tagihan untuk dibayar bersama.",
                },
            ],
        },
        Chapter {
            id: 46,
            part: "Bagian V • Percakapan Situasional Dunia Nyata",
            number_label: "Bab 46",
            title: "Small Talk, Berteman & Membangun Koneksi Sosial Tanpa Canggung",
            subtitle: "Cara membuka obrolan ringan dengan orang baru, membicarakan hobi atau film, serta menolak ajakan secara halus tanpa menyakiti perasaan.",
            level: "Menengah",
            read_minutes: 10,
            core_analogy: "Small talk bukan basa-basi palsu—ia adalah jembatan pemecah es (icebreaker) untuk menemukan kesamaan minat dengan orang lain.",
            sections: vec![
                SectionBlock {
                    heading: "1. Membuka Obrolan & Menolak Ajakan Secara Halus",
                    paragraphs: vec![
                        "Gunakan pembuka ramah ini saat bertemu kenalan baru atau tamu podcast:",
                    ],
                    bullets: vec![
                        "Pembuka ringan: 'How's your week going so far?' / 'Are you from around here?'",
                        "Menanyakan minat: 'What do you like doing in your free time?' / 'Have you watched any good movies lately?'",
                        "Menolak ajakan dengan sopan: 'I'd love to, but I already have plans tonight. Maybe next weekend!'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Cara Menolak Ajakan Tanpa Terdengar Kasar",
                    headers: vec!["❌ Terlalu Kasar", "✅ Sopan & Hangat"],
                    rows: vec![
                        vec!["I don't want to go.", "I'm gonna have to pass tonight, sorry!"],
                        vec!["I am busy.", "I'd love to join, but I have an early shift tomorrow."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I'd love to hang out tonight, but I have to wake up at 5 AM tomorrow—rain check?",
                    phonetic: "aid lav tu heng aut tu-nait, bat ai hav tu weik ap et faiv ei-em tu-mo-rou—rein chek",
                    id: "Aku pengen banget nongkrong malam ini, tapi besok aku harus bangun jam 5 pagi—kapan-kapan dijadwal ulang ya?",
                    context: "'Rain check?' adalah ungkapan populer untuk menjadwalkan ulang ajakan secara ramah",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Berkenalan & Ngobrol Santai",
                lines: vec![
                    DialogueLine {
                        speaker: "Guest",
                        en: "Thanks for having me on your podcast, Haikal! How long have you been doing this?",
                        id: "Makasih udah ngundang aku di podcast-mu, Haikal! Udah berapa lama bikin ini?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I just started recently! I really enjoy hearing people's stories and practicing my speaking skills.",
                        id: "Aku baru mulai akhir-akhir ini! Aku senang banget dengerin cerita orang sekaligus melatih skill ngobrolku.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "How old are you? Are you married? (langsung saat baru kenal)",
                    right: "What kind of work or projects are you into lately?",
                    reason: "Menanyakan usia atau status pernikahan langsung saat baru kenal dianggap kurang sopan di budaya berbahasa Inggris.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Apa maksud ungkapan 'Can I take a rain check?' saat diajak makan malam?",
                    options: vec!["Apakah di luar sedang hujan?", "Boleh kita jadwal ulang di lain waktu?", "Boleh saya pinjam payung?", "Saya sudah kenyang."],
                    answer_index: 1,
                    explanation: "'Rain check' berarti menunda ajakan ke kesempatan berikutnya dengan ramah.",
                },
            ],
        },

        // =====================================================================
        // BAGIAN VI: KEFASIHAN LISAN, PEMAHAMAN & MASTER REVIEW (BAB 47 - BAB 50)
        // =====================================================================
        Chapter {
            id: 47,
            part: "Bagian VI • Kefasihan Lisan, Pemahaman & Master Review",
            number_label: "Bab 47",
            title: "Connected Speech & Reductions: Rahasia Bicara Cepat Seperti Native",
            subtitle: "Memahami peleburan kata lisan seperti 'gonna, wanna, gotta, lemme, gimme, whatcha' serta sambungan bunyi antar-kata.",
            level: "Menengah - Mahir",
            read_minutes: 11,
            core_analogy: "Di buku teks, kata berdiri terpisah; di mulut manusia, kata-kata melebur agar hemat napas ('What are you going to do?' → 'Whatcha gonna do?').",
            sections: vec![
                SectionBlock {
                    heading: "1. Daftar Peleburan Lisan & Linking Sounds",
                    paragraphs: vec![
                        "Gunakan bentuk ini saat berbicara santai (jangan dipakai di email formal):",
                    ],
                    bullets: vec![
                        "Going to → Gonna | Want to → Wanna | Got to → Gotta.",
                        "Let me → Lemme | Give me → Gimme | Kind of → Kinda.",
                        "What are you → Whatcha | Did you → Didja.",
                        "Linking konsonan + vokal: 'Check it out' → 'che-ki-taut' | 'Pick it up' → 'pi-ki-tup'.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Tulisan Baku vs Ucapan Cepat",
                    headers: vec!["Tulisan", "Ucapan", "Contoh"],
                    rows: vec![
                        vec!["going to", "gonna", "I'm gonna grab dinner now."],
                        vec!["want to", "wanna", "Do you wanna test this app?"],
                        vec!["let me", "lemme", "Lemme check the receipt first."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Gimme a sec, lemme check if the update is already live!",
                    phonetic: "gi-mi e sek, le-mi chek if dhi ap-deit iz ol-re-di laiv",
                    id: "Kasih aku sedetik, biar aku cek apakah pembaruannya udah live!",
                    context: "Kombinasi 'gimme' dan 'lemme' yang super natural",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Obrolan Cepat Sebelum Berangkat",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "Whatcha gonna do after work today?",
                        id: "Kamu mau ngapain pulang kerja hari ini?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I gotta buy some fruit first, then I'm gonna head straight back to my room.",
                        id: "Aku harus beli buah dulu, habis itu aku mau langsung balik ke kamar kos.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I'm gonna to sleep now.",
                    right: "I'm gonna sleep now.",
                    reason: "'Gonna' sudah mengandung 'to', jadi jangan tambahkan 'to' lagi.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah penggunaan 'wanna' yang benar secara lisan?",
                    options: vec!["Do you wanna grab coffee?", "Do you wanna to grab coffee?", "Does he wanna goes?", "I am wanna sleep."],
                    answer_index: 0,
                    explanation: "'Wanna' menggantikan 'want to' dan langsung diikuti Verb 1 murni ('grab').",
                },
            ],
        },
        Chapter {
            id: 48,
            part: "Bagian VI • Kefasihan Lisan, Pemahaman & Master Review",
            number_label: "Bab 48",
            title: "Pelafalan Jebakan: Silent Letters, Word Stress & Bunyi Mirip",
            subtitle: "Menghindari salah ucap pada kata berhuruf bisu ('receipt, honest, hour, island') serta membedakan pasangan bunyi mirip.",
            level: "Menengah",
            read_minutes: 10,
            core_analogy: "Ejaan bahasa Inggris menyimpan sejarah lama—beberapa huruf tetap ditulis di kertas tetapi sengaja dibisukan saat diucapkan.",
            sections: vec![
                SectionBlock {
                    heading: "1. Huruf Bisu (Silent Letters) & Pasangan Bunyi",
                    paragraphs: vec![
                        "Perhatikan huruf-huruf yang tidak boleh dibunyikan berikut:",
                    ],
                    bullets: vec![
                        "Huruf P bisu: receipt (dibaca: ri-siit, bukan ri-seip), psychology (sai-ko-lo-ji).",
                        "Huruf H bisu: honest (o-nest), hour (au-er), ghost (goust).",
                        "Huruf K & W bisu: know (nou), knife (naif), knee (nii), write (rait), wrong (rong).",
                        "Huruf S & T bisu: island (ai-lend), listen (li-sen), castle (ka-sel).",
                        "Pasangan bunyi pendek vs panjang: ship (kapal) vs sheep (domba) | live (tinggal) vs leave (pergi) | snack (camilan) vs snake (ular).",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kata dengan Huruf Bisu Paling Sering Muncul",
                    headers: vec!["Kata", "Huruf Bisu", "Cara Baca Benar"],
                    rows: vec![
                        vec!["Receipt", "p", "ri-siit"],
                        vec!["Honest", "h", "o-nest"],
                        vec!["Island", "s", "ai-lend"],
                        vec!["Knife", "k", "naif"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Honestly, I always double-check my receipt before leaving the store.",
                    phonetic: "o-nest-li, ai ol-weiz da-bel-chek mai ri-siit bi-for lii-ving dhe stor",
                    id: "Jujur, aku selalu mengecek ulang struk belanjaku sebelum keluar dari toko.",
                    context: "Melatih dua kata berhuruf bisu sekaligus ('Honestly' dan 'receipt')",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Latihan Pelafalan Bersama",
                lines: vec![
                    DialogueLine {
                        speaker: "Dina",
                        en: "Wait, how do you pronounce the word 'receipt' again?",
                        id: "Tunggu, gimana cara ngucapin kata 'receipt' tadi?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "It's 'ri-siit'—the letter P is completely silent!",
                        id: "Dibacanya 'ri-siit'—huruf P-nya benar-benar bisu!",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Membaca 'island' menjadi 'is-land' atau 'receipt' menjadi 'ri-seip'.",
                    right: "Dibaca 'ai-lend' dan 'ri-siit'.",
                    reason: "Huruf 's' pada 'island' dan 'p' pada 'receipt' tidak diucapkan.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Huruf manakah yang bisu (tidak diucapkan) pada kata 'receipt'?",
                    options: vec!["Huruf p", "Huruf r", "Huruf t", "Huruf c"],
                    answer_index: 0,
                    explanation: "Huruf 'p' pada 'receipt' tidak dibaca, sehingga dilafalkan 'ri-siit'.",
                },
            ],
        },
        Chapter {
            id: 49,
            part: "Bagian VI • Kefasihan Lisan, Pemahaman & Master Review",
            number_label: "Bab 49",
            title: "Reading Comprehension: Kisah Nyata & Kekuatan Kebiasaan Kecil",
            subtitle: "Melatih daya tangkap membaca teks panjang melalui cerita inspiratif yang dekat dengan keseharian anak muda mandiri.",
            level: "Menengah - Mahir",
            read_minutes: 13,
            core_analogy: "Membaca paragraf panjang itu seperti melihat lukisan besar: pahami dulu alur ceritanya secara utuh sebelum membedah detail tiap kata.",
            sections: vec![
                SectionBlock {
                    heading: "Bacaan Utama • Building Big Dreams from a Small Boarding Room",
                    paragraphs: vec![
                        "Every afternoon, right after wrapping up his morning retail shift in West Semarang, nineteen-year-old Haikal heads back to his small boarding room, brews a hot cup of tea, and opens his Android smartphone. While most people view a phone purely as a device for scrolling social media, he turns his pocket-sized screen into a portable software workshop.",
                        "At first, writing scripts and compiling Rust web servers on a touch screen felt frustrating. However, instead of throwing in the towel, he learned to read error messages patiently, break big features into tiny testable pieces, and celebrate every small win along the way.",
                        "Within just a few months, those quiet late-night sessions evolved into real, working applications—from offline expense trackers to a complete 50-chapter interactive English book. His journey is a vivid reminder that consistency and curiosity matter far more than owning expensive gear.",
                    ],
                    bullets: vec![
                        "Wrapping up = menyelesaikan bagian akhir.",
                        "Throwing in the towel = menyerah kalah.",
                        "Evolved into = berkembang menjadi.",
                        "Vivid reminder = pengingat yang nyata dan kuat.",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "Terjemahan Alami Bacaan",
                    paragraphs: vec![
                        "Setiap sore, tepat setelah menyelesaikan shift ritel paginya di Semarang Barat, Haikal yang berusia sembilan belas tahun kembali ke kamar kosnya yang mungil, menyeduh secangkir teh hangat, dan membuka ponsel Android-nya. Sementara kebanyakan orang memandang ponsel semata-mata sebagai alat menggulir media sosial, ia mengubah layar seukuran sakunya menjadi bengkel perangkat lunak portabel.",
                        "Pada awalnya, menulis skrip dan mengompilasi server web Rust di layar sentuh terasa bikin frustrasi. Namun, alih-alih menyerah, ia belajar membaca pesan error dengan sabar, memecah fitur besar menjadi bagian kecil yang mudah diuji, dan merayakan setiap kemenangan kecil di sepanjang jalan.",
                        "Hanya dalam beberapa bulan, sesi malam yang tenang itu berkembang menjadi aplikasi nyata—mulai dari pencatat pengeluaran offline hingga buku bahasa Inggris interaktif 50 bab yang lengkap. Perjalanannya menjadi pengingat nyata bahwa konsistensi dan rasa ingin tahu jauh lebih penting daripada memiliki peralatan mahal.",
                    ],
                    bullets: vec![],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kosakata Kunci dari Bacaan",
                    headers: vec!["Frasa", "Arti Kontekstual"],
                    rows: vec![
                        vec!["head back", "kembali pulang ke tempat asal"],
                        vec!["throw in the towel", "menyerah"],
                        vec!["break into tiny pieces", "memecah menjadi bagian kecil"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Consistency and curiosity matter far more than owning expensive equipment.",
                    phonetic: "kon-sis-ten-si end kyu-ri-o-si-ti me-ter far mor dhan ou-ning eks-pen-siv i-kwip-ment",
                    id: "Konsistensi dan rasa ingin tahu jauh lebih penting daripada memiliki peralatan mahal.",
                    context: "Pesan utama dari bacaan Bab 49",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Refleksi Setelah Membaca",
                lines: vec![
                    DialogueLine {
                        speaker: "Mentor",
                        en: "What's your biggest takeaway from that passage?",
                        id: "Pelajaran terbesar apa yang kamu ambil dari bacaan tadi?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "That breaking big goals into tiny daily steps keeps you moving without burning out.",
                        id: "Bahwa memecah target besar jadi langkah kecil harian bikin kita terus maju tanpa kehabisan tenaga.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Instead of throw in the towel, he kept trying.",
                    right: "Instead of throwing in the towel, he kept trying.",
                    reason: "Setelah 'instead of', kata kerja wajib berbentuk Verb-ing ('throwing').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Apa arti idiom 'throw in the towel'?",
                    options: vec!["Menyerah saat menghadapi kesulitan.", "Membersihkan layar HP.", "Beristirahat setelah mandi.", "Membeli barang baru."],
                    answer_index: 0,
                    explanation: "'Throw in the towel' adalah idiom populer yang bermakna menyerah.",
                },
            ],
        },
        Chapter {
            id: 50,
            part: "Bagian VI • Kefasihan Lisan, Pemahaman & Master Review",
            number_label: "Bab 50",
            title: "Master Cheat Sheet Anti-Indonesianisms & Sistem Latihan 20 Menit",
            subtitle: "Membersihkan kebiasaan terjemahan kata-per-kata khas Indonesia serta panduan rutinitas latihan bersuara 20 menit sehari menuju kefasihan sejati.",
            level: "Semua Level",
            read_minutes: 12,
            core_analogy: "Membaca teori bahasa Inggris tanpa melatih otot mulut seperti membaca buku renang di atas kasur. Dua puluh menit bersuara lantang setiap hari jauh lebih ampuh daripada belajar tiga jam sekali seminggu.",
            sections: vec![
                SectionBlock {
                    heading: "1. Membersihkan Kebiasaan 'Indonesianisms'",
                    paragraphs: vec![
                        "Ganti terjemahan mentah berikut dengan ungkapan autentik penutur asli:",
                    ],
                    bullets: vec![
                        "Jangan bilang 'Thanks before' → Katakan 'Thanks in advance!'",
                        "Jangan bilang 'Keep spirit!' → Katakan 'Hang in there! / You got this!'",
                        "Jangan bilang 'My phone is lowbat' → Katakan 'My phone is dying / My battery is low.'",
                        "Jangan bilang 'I ever go to...' → Katakan 'I've been to...'",
                        "Jangan bilang 'I am boring' (saat bosan) → Katakan 'I'm bored.'",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Sistem Latihan 20 Menit Sehari dari Kamar Kos",
                    paragraphs: vec![
                        "Jalankan empat langkah singkat ini setiap hari tanpa perlu menunggu partner bule:",
                    ],
                    bullets: vec![
                        "Menit 0–5 (Shadowing): Ulangi 5 contoh kalimat dengan suara lantang dan intonasi alami.",
                        "Menit 5–10 (Live Narration): Ceritakan apa yang sedang kamu lakukan sekarang dalam bahasa Inggris.",
                        "Menit 10–15 (One-Minute Story): Ceritakan satu kejadian hari ini selama 60 detik tanpa berhenti.",
                        "Menit 15–20 (Active Recall): Tutup layar dan ucapkan 3 kosakata atau ekspresi baru dari hari ini.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "10 Terjemahan Mentah vs Ungkapan Native Speaker",
                    headers: vec!["❌ Terjemahan Mentah", "✅ Ungkapan Native Alami"],
                    rows: vec![
                        vec!["Thanks before.", "Thanks in advance!"],
                        vec!["Keep spirit!", "You got this! / Hang in there!"],
                        vec!["My phone is lowbat.", "My phone is about to die."],
                        vec!["I ever went to Bali.", "I've been to Bali."],
                        vec!["I am boring.", "I am bored."],
                        vec!["Long time no see you.", "Long time no see!"],
                        vec!["I'm still on the way.", "I'm on my way!"],
                        vec!["Wait, I want to toilet.", "Excuse me, I need to use the restroom."],
                        vec!["Please repeat again.", "Could you say that again?"],
                        vec!["What is your hobby?", "What do you like doing in your free time?"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "You made it through all fifty chapters—keep speaking out loud every day, you got this!",
                    phonetic: "yu meid it thru ol fif-ti chep-terz—kiip spii-king aut laud ev-ri dei, yu got dhis",
                    id: "Kamu berhasil menuntaskan seluruh lima puluh bab—terus latihan bersuara tiap hari, kamu pasti bisa!",
                    context: "Penutup penuh semangat menuju kefasihan nyata",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Kelulusan 50 Bab & Langkah Selanjutnya",
                lines: vec![
                    DialogueLine {
                        speaker: "Mentor",
                        en: "Fifty chapters completed! How does English feel to you now compared to Chapter 1?",
                        id: "Lima puluh bab tuntas! Gimana rasanya bahasa Inggris buatmu sekarang dibanding Bab 1?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Honestly, it feels way more natural now! From basic nouns and daily routines to real conversations, everything connects together.",
                        id: "Jujur, sekarang terasa jauh lebih alami! Dari nama benda dasar dan kegiatan harian sampai percakapan nyata, semuanya nyambung jadi satu.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Keep spirit for your study!",
                    right: "You got this! Keep up the great work!",
                    reason: "'Keep spirit' bukan ungkapan alami; gunakan 'You got this!' untuk menyemangati.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah pengganti alami untuk 'Thanks before'?",
                    options: vec!["Thanks in advance!", "Thank you before!", "Before thanks!", "Thanks earlier!"],
                    answer_index: 0,
                    explanation: "'Thanks in advance!' adalah frasa standar untuk mengucapkan terima kasih sebelumnya.",
                },
            ],
        },
    ]
}
