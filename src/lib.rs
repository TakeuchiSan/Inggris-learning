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
            "book_title": "Mastering English: Panduan Lengkap dari Nol hingga Percakapan Nyata",
            "edition": "Edisi Lengkap • Rust Backend",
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
                    snippet: ch.core_analogy.chars().take(150).collect::<String>() + "...",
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
                            snippet: p.chars().take(160).collect::<String>() + "...",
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

        hits.truncate(25);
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
            "service": "Buku Bahasa Inggris Rust API",
            "endpoints": [
                "/api/index?action=toc",
                "/api/index?action=chapter&id=1",
                "/api/index?action=search&q=because"
            ]
        })
        .to_string(),
    )
}

pub fn build_book() -> Vec<Chapter> {
    vec![
        Chapter {
            id: 1,
            part: "Bagian I • Fondasi Tata Bahasa",
            number_label: "Bab 01",
            title: "Cara Kerja Kalimat & Pronouns",
            subtitle: "Memahami pola pikir bahasa Inggris, kata ganti orang, dan rahasia penggunaan To Be (am, is, are).",
            level: "Dasar",
            read_minutes: 7,
            core_analogy: "Bayangkan setiap kalimat bahasa Inggris seperti kereta api: wajib memiliki LOKOMOTIF (Kata Kerja / Verb). Jika di kalimat itu tidak ada aktivitas fisik seperti makan atau berlari, kita harus memasang lokomotif cadangan bernama TO BE (am, is, are) agar kalimatnya sah secara tata bahasa.",
            sections: vec![
                SectionBlock {
                    heading: "1. Mengapa Kalimat Bahasa Inggris Butuh 'To Be'?",
                    paragraphs: vec![
                        "Dalam bahasa Indonesia, kita bisa langsung berkata 'Saya lapar' atau 'Dia di rumah' tanpa kata penghubung di tengah. Di bahasa Inggris, kalimat tanpa kata kerja dianggap rusak atau belum selesai.",
                        "Oleh karena itu, kalimat dibagi menjadi dua jalur besar: Kalimat Verbal (memiliki kata kerja aksi seperti eat, work, study, buy) dan Kalimat Nominal (menjelaskan sifat, profesi, kondisi, atau lokasi menggunakan am, is, are).",
                    ],
                    bullets: vec![
                        "Gunakan AM khusus untuk I (Saya) → I am tired (Saya lelah).",
                        "Gunakan IS untuk subjek tunggal: He (dia laki-laki), She (dia perempuan), It (benda/hewan/situasi) → She is a barista.",
                        "Gunakan ARE untuk subjek jamak atau kamu: You, We, They → They are ready.",
                        "JANGAN menggabungkan To Be dengan Verb-1! Salah besar menulis 'I am go' — cukup tulis 'I go'.",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Jalur 1 • Kalimat Aksi (Verbal)",
                            formula: "Subject + Verb 1 (s/es untuk He/She/It) + Object",
                            note: "Contoh: I drink coffee. / He drinks coffee.",
                        },
                        FormulaBox {
                            label: "Jalur 2 • Kalimat Kondisi/Sifat (Nominal)",
                            formula: "Subject + am / is / are + Kata Sifat / Benda / Tempat",
                            note: "Contoh: The burger is delicious. / We are at the store.",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Perbedaan Subject, Object, dan Kepemilikan",
                    paragraphs: vec![
                        "Salah satu kesalahan paling umum pemula adalah memakai kata 'I' atau 'He' di bagian belakang kalimat. Padahal dalam bahasa Inggris, posisi pelaku di depan (Subject) berbeda bentuknya dengan sasaran di belakang (Object).",
                    ],
                    bullets: vec![
                        "Subject (Pelaku di depan): I, You, We, They, He, She, It.",
                        "Object (Sasaran di belakang kata kerja/preposisi): me, you, us, them, him, her, it.",
                        "Possessive Adjective (Milik + Kata Benda): my book, your phone, his car, her bag.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Peta Lengkap Kata Ganti (Pronouns)",
                    headers: vec!["Subject (Depan)", "Object (Belakang)", "Milik (+ Benda)", "To Be (Sekarang)"],
                    rows: vec![
                        vec!["I (Saya)", "me", "my ...", "am"],
                        vec!["You (Kamu/Kalian)", "you", "your ...", "are"],
                        vec!["We (Kami/Kita)", "us", "our ...", "are"],
                        vec!["They (Mereka)", "them", "their ...", "are"],
                        vec!["He (Dia laki-laki)", "him", "his ...", "is"],
                        vec!["She (Dia perempuan)", "her", "her ...", "is"],
                        vec!["It (Benda/Cuaca/Hal)", "it", "its ...", "is"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I like a big burger with extra mozzarella cheese.",
                    phonetic: "ai laik e big ber-ger with eks-tra mot-sa-re-la chiiz",
                    id: "Saya suka burger besar dengan ekstra keju mozzarella.",
                    context: "Kalimat verbal dengan kata kerja 'like'",
                },
                ExampleSentence {
                    en: "The restaurant is very crowded tonight.",
                    phonetic: "dhe res-to-rant is ve-ri krau-ded tu-nait",
                    id: "Restorannya sangat ramai malam ini.",
                    context: "Kalimat nominal memakai 'is' + kata sifat 'crowded'",
                },
                ExampleSentence {
                    en: "Please send the receipt to me on WhatsApp.",
                    phonetic: "pliiz send dhe ri-siit tu mi on wats-ap",
                    id: "Tolong kirim struknya ke saya lewat WhatsApp.",
                    context: "Memakai object 'me' setelah kata 'to'",
                },
                ExampleSentence {
                    en: "He works at a minimarket near my boarding house.",
                    phonetic: "hi werks et e mi-ni-mar-ket nir mai bor-ding haus",
                    id: "Dia bekerja di sebuah minimarket dekat kos saya.",
                    context: "Verb ditambah -s karena subjeknya 'He'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Pertemuan Singkat di Kedai Makan",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "Hi! Are you waiting for someone?",
                        id: "Hai! Apakah kamu sedang menunggu seseorang?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "No, I am just ordering dinner. Their burgers are really good.",
                        id: "Tidak, saya cuma memesan makan malam. Burger mereka enak banget.",
                    },
                    DialogueLine {
                        speaker: "Raka",
                        en: "Nice! I usually order pizza, but maybe I will try a burger tonight.",
                        id: "Mantap! Saya biasanya pesan pizza, tapi mungkin malam ini saya coba burger.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I am agree with you.",
                    right: "I agree with you.",
                    reason: "'Agree' adalah kata kerja (Verb), jadi tidak boleh didahului 'am'.",
                },
                MistakeItem {
                    wrong: "She very busy today.",
                    right: "She is very busy today.",
                    reason: "'Busy' adalah kata sifat (sibuk), wajib memakai 'is' setelah 'She'.",
                },
                MistakeItem {
                    wrong: "Call I later.",
                    right: "Call me later.",
                    reason: "Posisi di belakang kata kerja wajib memakai bentuk Object ('me'), bukan 'I'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah kalimat yang paling tepat secara tata bahasa?",
                    options: vec![
                        "They is happy today.",
                        "They are happy today.",
                        "They happy today.",
                        "They are work happy.",
                    ],
                    answer_index: 1,
                    explanation: "Subjek 'They' berpasangan dengan 'are' untuk menjelaskan kata sifat 'happy'.",
                },
                QuizItem {
                    question: "Lengkapi kalimat: 'My friend helps ___ every morning.'",
                    options: vec!["I", "my", "me", "am"],
                    answer_index: 2,
                    explanation: "Setelah kata kerja 'helps', kita membutuhkan Object pronoun yaitu 'me'.",
                },
            ],
        },
        Chapter {
            id: 2,
            part: "Bagian I • Fondasi Tata Bahasa",
            number_label: "Bab 02",
            title: "5W + 1H, Why & Because, serta Cara Bertanya",
            subtitle: "Kunci bertanya dengan percaya diri dan menjelaskan alasan secara runtut tanpa bingung menyusun kata.",
            level: "Dasar",
            read_minutes: 8,
            core_analogy: "Dalam bahasa Inggris, tanda tanya bukan cuma intonasi di akhir kalimat seperti bahasa Indonesia. Kata bantu (do, does, did, am, is, are, can) harus maju ke depan subjek seperti lampu sein sebelum mobil berbelok.",
            sections: vec![
                SectionBlock {
                    heading: "1. Membedakan Why, Because, dan Because of",
                    paragraphs: vec![
                        "Banyak pembelajar bingung merangkai pertanyaan alasan dan jawabannya. Kuncinya sederhana: 'Why' dipakai untuk menanyakan sebab (Mengapa/Kenapa), sedangkan 'Because' dipakai untuk menjawab dengan kalimat lengkap (Subjek + Kata Kerja).",
                        "Jika setelah kata 'karena' kamu hanya menyebut kata benda tanpa kata kerja (misalnya: karena hujan, karena macet), gunakan 'Because of'.",
                    ],
                    bullets: vec![
                        "Why + kata bantu + subjek + verb? → Why did you wake up late? (Kenapa kamu bangun telat?)",
                        "Because + subjek + verb → Because my alarm didn't ring. (Karena alarmku tidak bunyi.)",
                        "Because of + kata benda → We arrived late because of the heavy rain. (Kami tiba telat karena hujan deras.)",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Pola Tanya Verbal (Dengan Kata Kerja)",
                            formula: "5W1H + do / does / did + Subject + Verb 1 ?",
                            note: "Contoh: Where do you live? / Why does she look tired?",
                        },
                        FormulaBox {
                            label: "Pola Tanya Nominal (Tanpa Kata Kerja)",
                            formula: "5W1H + am / is / are / was / were + Subject + Keterangan ?",
                            note: "Contoh: Why are you so quiet? / Where is my charger?",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Enam Kata Tanya Sakti (5W + 1H)",
                    paragraphs: vec![
                        "Menguasai enam kata tanya ini membuka 80% percakapan sehari-hari karena kamu bisa menggali informasi apa pun dari lawan bicara.",
                    ],
                    bullets: vec![
                        "What (Apa) → What do you want to eat? (Kamu mau makan apa?)",
                        "Where (Di mana / Ke mana) → Where are you going? (Kamu mau pergi ke mana?)",
                        "When (Kapan) → When does your shift start? (Kapan shift kerjamu mulai?)",
                        "Who (Siapa) → Who is that guy? (Siapa pria itu?)",
                        "Why (Mengapa) → Why do you learn English? (Mengapa kamu belajar bahasa Inggris?)",
                        "How (Bagaimana / Berapa) → How much is this? (Berapa harga ini?) / How are you? (Apa kabar?)",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Panduan Cepat Why vs Because vs So",
                    headers: vec!["Kata", "Fungsi", "Contoh Kalimat"],
                    rows: vec![
                        vec!["Why", "Menanyakan alasan", "Why are you smiling? (Kenapa kamu senyum-senyum?)"],
                        vec!["Because", "Menjelaskan sebab (+ kalimat)", "I am happy because I passed the test."],
                        vec!["Because of", "Menjelaskan sebab (+ benda)", "The store is closed because of a power outage."],
                        vec!["So", "Menyatakan akibat (Jadi/Maka)", "I was hungry, so I bought a burger."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Why do you like learning programming on your phone?",
                    phonetic: "wai du yu laik ler-ning pro-gra-ming on yor foun",
                    id: "Kenapa kamu suka belajar pemrograman di HP kamu?",
                    context: "Memakai 'Why do you...' untuk menanyakan kebiasaan",
                },
                ExampleSentence {
                    en: "Because I can practice coding anywhere, even during my break.",
                    phonetic: "bi-koz ai ken prak-tis ko-ding e-ni-wer, i-ven dyu-ring mai breik",
                    id: "Karena saya bisa latihan ngoding di mana saja, bahkan saat jam istirahat.",
                    context: "Menjawab pertanyaan 'Why' secara alami",
                },
                ExampleSentence {
                    en: "How long does it take to get to Semarang city center?",
                    phonetic: "hau long daz it teik tu get tu Se-ma-rang si-ti sen-ter",
                    id: "Berapa lama waktu yang dibutuhkan untuk sampai ke pusat kota Semarang?",
                    context: "Menanyakan durasi perjalanan",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Bertanya Alasan Saat Jam Istirahat Kerja",
                lines: vec![
                    DialogueLine {
                        speaker: "Dina",
                        en: "Hey, why do you look so sleepy today?",
                        id: "Hei, kenapa kamu kelihatan ngantuk banget hari ini?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Because I stayed up until 2 AM building my Rust web app!",
                        id: "Karena aku begadang sampai jam 2 pagi bikin aplikasi web Rust!",
                    },
                    DialogueLine {
                        speaker: "Dina",
                        en: "No wonder! You should grab a strong coffee before the next shift.",
                        id: "Pantas saja! Kamu sebaiknya beli kopi yang kuat sebelum shift berikutnya.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Why you are late?",
                    right: "Why are you late?",
                    reason: "Dalam kalimat tanya, 'are' harus diletakkan sebelum subjek 'you'.",
                },
                MistakeItem {
                    wrong: "I stayed at home because rain.",
                    right: "I stayed at home because of the rain. / because it was raining.",
                    reason: "'Rain' saja adalah kata benda, jadi harus memakai 'because of'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih pertanyaan yang benar untuk menanyakan tempat tinggal:",
                    options: vec![
                        "Where you live?",
                        "Where do you live?",
                        "Where are you live?",
                        "Where does you live?",
                    ],
                    answer_index: 1,
                    explanation: "Karena 'live' adalah kata kerja dan subjeknya 'you', gunakan kata bantu 'do'.",
                },
            ],
        },
        Chapter {
            id: 3,
            part: "Bagian II • Waktu & Struktur Kalimat",
            number_label: "Bab 03",
            title: "5 Tenses Inti untuk 90% Percakapan Nyata",
            subtitle: "Berhenti menghafal 16 rumus sekaligus. Kuasai 5 waktu utama ini dan kamu sudah siap berbicara untuk masa lalu, sekarang, dan masa depan.",
            level: "Dasar - Menengah",
            read_minutes: 10,
            core_analogy: "Dalam bahasa Indonesia, kata 'makan' tidak pernah berubah bentuk—kita cukup menambah kata 'kemarin', 'sedang', 'sudah', atau 'akan'. Di bahasa Inggris, KATA KERJANYA yang berubah seragam sesuai jam terjadinya peristiwa.",
            sections: vec![
                SectionBlock {
                    heading: "1. Lima Mesin Waktu Utama dalam Bahasa Inggris",
                    paragraphs: vec![
                        "Alih-alih pusing dengan 16 tenses akademik, penutur asli (native speakers) dalam obrolan harian hampir selalu berputar di lima pola waktu ini saja.",
                    ],
                    bullets: vec![
                        "Simple Present (Rutinitas & Fakta): I drink water every morning. (Saya minum air tiap pagi.)",
                        "Present Continuous (Sedang berlangsung detik ini): I am drinking water right now. (Saya sedang minum air sekarang.)",
                        "Simple Past (Sudah selesai di masa lalu): I drank coffee yesterday. (Saya minum kopi kemarin.)",
                        "Present Perfect (Sudah terjadi / pengalaman tanpa waktu spesifik): I have eaten lunch. (Saya sudah makan siang.)",
                        "Simple Future (Rencana / keputusan akan datang): I will buy a new laptop next year. (Saya akan beli laptop baru tahun depan.)",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Sedang Terjadi (Present Continuous)",
                            formula: "Subject + am/is/are + Verb-ing",
                            note: "Contoh: She is checking the store inventory right now.",
                        },
                        FormulaBox {
                            label: "Sudah Terjadi (Present Perfect)",
                            formula: "Subject + have/has + Verb 3",
                            note: "Contoh: I have finished my shift. (Saya sudah menyelesaikan shift saya.)",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Perbedaan 'Will' vs 'Going to' untuk Masa Depan",
                    paragraphs: vec![
                        "Keduanya berarti 'akan', tetapi nuansanya berbeda. Gunakan 'will' untuk keputusan spontan yang baru dipikirkan saat berbicara, atau janji. Gunakan 'going to' untuk rencana yang sudah dipersiapkan sebelumnya.",
                    ],
                    bullets: vec![
                        "Spontan (will): 'The phone is ringing. I will answer it!' (Teleponnya bunyi. Saya angkat ya!)",
                        "Terencana (going to): 'I am going to visit my parents this weekend.' (Saya berencana mengunjungi orang tua akhir pekan ini.)",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Perbandingan 5 Tenses Utama dalam Satu Kata Kerja (Work / Eat)",
                    headers: vec!["Waktu", "Penanda Waktu", "Contoh Kalimat", "Arti Indonesia"],
                    rows: vec![
                        vec!["Simple Present", "every day, usually", "I work in Semarang.", "Saya bekerja di Semarang."],
                        vec!["Present Continuous", "now, right now", "I am working right now.", "Saya sedang bekerja sekarang."],
                        vec!["Simple Past", "yesterday, last night", "I worked overtime yesterday.", "Saya lembur kemarin."],
                        vec!["Present Perfect", "already, just, ever", "I have already eaten.", "Saya sudah makan."],
                        vec!["Simple Future", "tomorrow, next week", "I will rest tomorrow.", "Saya akan istirahat besok."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I worked the morning shift yesterday, so I went to sleep early.",
                    phonetic: "ai werkt dhe mor-ning shift yes-ter-dei, so ai went tu sliip er-li",
                    id: "Saya masuk shift pagi kemarin, jadi saya tidur lebih awal.",
                    context: "Simple Past memakai Verb 2 (worked, went)",
                },
                ExampleSentence {
                    en: "Have you ever tried authentic Italian pizza?",
                    phonetic: "hav yu e-ver traid o-then-tik i-ta-lyan pit-sa",
                    id: "Apakah kamu pernah mencoba pizza Italia asli?",
                    context: "Present Perfect untuk menanyakan pengalaman hidup",
                },
                ExampleSentence {
                    en: "Look at those dark clouds! It is going to rain soon.",
                    phonetic: "luk et dhouz dark klaudz! it is go-ing tu rein suun",
                    id: "Lihat awan gelap itu! Sebentar lagi akan hujan.",
                    context: "'Going to' dipakai karena sudah ada tanda nyata",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membahas Rencana Akhir Pekan",
                lines: vec![
                    DialogueLine {
                        speaker: "Bima",
                        en: "Have you finished your daily report yet?",
                        id: "Apakah kamu sudah menyelesaikan laporan harianmu?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yes, I finished it ten minutes ago. Now I am packing my bag.",
                        id: "Ya, saya menyelesaikannya sepuluh menit lalu. Sekarang saya sedang merapikan tas.",
                    },
                    DialogueLine {
                        speaker: "Bima",
                        en: "Awesome! What are you going to do after work?",
                        id: "Mantap! Kamu mau ngapain setelah pulang kerja?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I am going to grab a burger and relax at my boarding house.",
                        id: "Saya mau beli burger dan santai di kosan.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I have went to Jakarta last year.",
                    right: "I went to Jakarta last year.",
                    reason: "Jika ada keterangan waktu lampau yang spesifik ('last year'), wajib pakai Simple Past (Verb 2: went), bukan Present Perfect.",
                },
                MistakeItem {
                    wrong: "She is study English every night.",
                    right: "She studies English every night.",
                    reason: "'Every night' adalah rutinitas, gunakan Simple Present (studies), bukan 'is study'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi kalimat: 'Don't make noise! The baby ___ right now.'",
                    options: vec!["sleeps", "slept", "is sleeping", "will sleep"],
                    answer_index: 2,
                    explanation: "Penanda waktu 'right now' menunjukkan kejadian sedang berlangsung (Present Continuous: is sleeping).",
                },
            ],
        },
        Chapter {
            id: 4,
            part: "Bagian II • Waktu & Struktur Kalimat",
            number_label: "Bab 04",
            title: "Irregular Verbs & Modal Verbs (Can, Should, Must, Would)",
            subtitle: "Daftar kata kerja tak beraturan wajib hafal serta kata bantu sakti untuk meminta tolong, memberi saran, dan bersikap sopan.",
            level: "Dasar - Menengah",
            read_minutes: 9,
            core_analogy: "Modal Verbs (can, could, will, would, should, must) adalah 'bumbu rasa' pada kata kerja. Begitu kamu menaruh modal verb, kata kerja di belakangnya SELALU kembali ke bentuk dasar murni (Verb 1) tanpa -s, -ed, atau -ing.",
            sections: vec![
                SectionBlock {
                    heading: "1. Lima Modal Verbs Paling Berguna Setiap Hari",
                    paragraphs: vec![
                        "Modal verbs tidak pernah berubah bentuk meskipun subjeknya He, She, atau It. Tidak ada kata 'cans' atau 'musts'.",
                    ],
                    bullets: vec![
                        "Can (Bisa / Mampu): I can speak basic English. (Saya bisa bicara bahasa Inggris dasar.)",
                        "Could (Bisa — lebih sopan / bentuk lampau): Could you help me, please? (Bisakah Anda membantu saya?)",
                        "Should (Sebaiknya / Saran): You should drink more water. (Kamu sebaiknya minum lebih banyak air.)",
                        "Must / Have to (Harus / Wajib): We must arrive on time. (Kita harus tiba tepat waktu.)",
                        "Would like (Ingin — jauh lebih sopan daripada 'want'): I would like a medium iced coffee. (Saya ingin es kopi ukuran sedang.)",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Aturan Emas Modal Verbs",
                            formula: "Subject + Modal (can/should/must/would) + Verb 1 Murni",
                            note: "Contoh: She must go now. (Bukan 'must goes' atau 'must going').",
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "15 Irregular Verbs (Kata Kerja Tak Beraturan) Paling Sering Dipakai",
                    headers: vec!["Verb 1 (Sekarang)", "Verb 2 (Lampau)", "Verb 3 (Sudah)", "Arti"],
                    rows: vec![
                        vec!["go", "went", "gone", "pergi"],
                        vec!["eat", "ate", "eaten", "makan"],
                        vec!["drink", "drank", "drunk", "minum"],
                        vec!["buy", "bought", "bought", "membeli"],
                        vec!["bring", "brought", "brought", "membawa"],
                        vec!["take", "took", "taken", "mengambil"],
                        vec!["give", "gave", "given", "memberi"],
                        vec!["make", "made", "made", "membuat"],
                        vec!["see", "saw", "seen", "melihat"],
                        vec!["come", "came", "come", "datang"],
                        vec!["know", "knew", "known", "tahu / kenal"],
                        vec!["think", "thought", "thought", "berpikir"],
                        vec!["write", "wrote", "written", "menulis"],
                        vec!["read (riid)", "read (red)", "read (red)", "membaca"],
                        vec!["pay", "paid", "paid", "membayar"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Could you repeat that a little more slowly, please?",
                    phonetic: "kud yu ri-piit dhat e li-tel mor slou-li, pliiz",
                    id: "Bisakah Anda mengulanginya sedikit lebih pelan?",
                    context: "Kalimat penyelamat saat lawan bicara terlalu cepat",
                },
                ExampleSentence {
                    en: "I bought two bottles of mineral water at the store.",
                    phonetic: "ai bot tu bo-telz ov mi-ne-ral wo-ter et dhe stor",
                    id: "Saya membeli dua botol air mineral di toko.",
                    context: "Verb 2 dari 'buy' adalah 'bought'",
                },
                ExampleSentence {
                    en: "You should back up your code before deploying it.",
                    phonetic: "yu shud bek ap yor koud bi-for di-ploi-ing it",
                    id: "Kamu sebaiknya mencadangkan kodemu sebelum men-deploy-nya.",
                    context: "Memberi saran dengan 'should'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Memesan Makanan dengan Sopan",
                lines: vec![
                    DialogueLine {
                        speaker: "Cashier",
                        en: "Good evening! What would you like to order today?",
                        id: "Selamat malam! Anda ingin memesan apa hari ini?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I would like one double cheese burger and an iced tea, please.",
                        id: "Saya mau satu double cheese burger dan satu es teh, tolong.",
                    },
                    DialogueLine {
                        speaker: "Cashier",
                        en: "Sure! Would you like to pay by cash or QRIS?",
                        id: "Baik! Anda ingin membayar pakai tunai atau QRIS?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I will pay with QRIS. Can I get extra chili sauce?",
                        id: "Saya bayar pakai QRIS. Boleh saya minta saus sambal ekstra?",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "He can swims very fast.",
                    right: "He can swim very fast.",
                    reason: "Setelah modal 'can', kata kerja tidak boleh ditambah -s.",
                },
                MistakeItem {
                    wrong: "I buyed a new charger yesterday.",
                    right: "I bought a new charger yesterday.",
                    reason: "'Buy' adalah kata kerja tak beraturan; bentuk lampaunya 'bought', bukan 'buyed'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah cara paling sopan untuk memesan makanan di restoran?",
                    options: vec![
                        "Give me a burger.",
                        "I want burger now.",
                        "I would like a burger, please.",
                        "I must eat a burger.",
                    ],
                    answer_index: 2,
                    explanation: "'I would like ..., please' adalah standar sopan santun penutur asli saat memesan.",
                },
            ],
        },
        Chapter {
            id: 5,
            part: "Bagian II • Waktu & Struktur Kalimat",
            number_label: "Bab 05",
            title: "Artikel (A, An, The) & Kata Benda Terhitung vs Tak Terhitung",
            subtitle: "Kapan memakai 'a' vs 'an', kapan memakai 'the', serta perbedaan 'many' dan 'much' agar tidak salah hitung.",
            level: "Menengah",
            read_minutes: 8,
            core_analogy: "'A / An' artinya 'sebuah/seorang yang mana saja (belum spesifik)'. Begitu kedua pembicara sudah tahu benda mana yang dimaksud, benda itu naik pangkat memakai 'The'.",
            sections: vec![
                SectionBlock {
                    heading: "1. Rahasia 'A' vs 'An': Ikuti BUNYI, Bukan Huruf!",
                    paragraphs: vec![
                        "Banyak buku lama mengajarkan 'an' untuk huruf a, i, u, e, o. Aturan sebenarnya adalah BUNYI vokal saat diucapkan!",
                    ],
                    bullets: vec![
                        "An hour (baca: au-er → bunyi vokal 'a', walau huruf depannya 'h').",
                        "An umbrella (baca: am-bre-la → bunyi vokal 'a').",
                        "A university (baca: yu-ni-ver-si-ti → bunyi konsonan 'y', jadi pakai 'A'!).",
                        "A European country (baca: yu-ro-pi-an → bunyi konsonan 'y', pakai 'A'!).",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Countable (Bisa Dihitung) vs Uncountable (Tak Terhitung)",
                    paragraphs: vec![
                        "Cairan (water, coffee, milk), bubuk/butiran (sugar, rice, salt), dan konsep abstrak (money, information, advice, time) dianggap TIDAK BISA dihitung satu per satu dalam bahasa Inggris, sehingga tidak boleh ditambah -s di belakangnya.",
                    ],
                    bullets: vec![
                        "Pakai MANY & A FEW untuk benda bisa dihitung: many friends, a few apples, many customers.",
                        "Pakai MUCH & A LITTLE untuk benda tak terhitung: much water, a little sugar, how much money.",
                        "Jalan pintas aman: 'A lot of' bisa dipakai untuk KEDUANYA! (a lot of friends, a lot of money).",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Perbandingan Penentu Jumlah",
                    headers: vec!["Kata", "Untuk Benda", "Contoh Benar", "Contoh Salah"],
                    rows: vec![
                        vec!["Many", "Bisa dihitung (jamak)", "many burgers, many books", "many water"],
                        vec!["Much", "Tak terhitung", "much sugar, how much time", "much people"],
                        vec!["A few", "Sedikit (bisa dihitung)", "a few minutes", "a few money"],
                        vec!["A little", "Sedikit (tak terhitung)", "a little salt", "a little cars"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I bought a burger and an iced lemon tea. The burger was huge!",
                    phonetic: "ai bot e ber-ger end an aist le-mon ti. dhe ber-ger woz hyuuj",
                    id: "Saya beli sebuah burger dan segelas es teh lemon. Burgernya gede banget!",
                    context: "Awalnya pakai 'a burger', lalu kalimat kedua jadi 'The burger'",
                },
                ExampleSentence {
                    en: "Can you give me a little more information about this promo?",
                    phonetic: "ken yu giv mi e li-tel mor in-for-mei-shon e-baut dhis pro-mo",
                    id: "Bisakah Anda memberi saya sedikit informasi tambahan tentang promo ini?",
                    context: "'Information' tidak pernah memakai -s ('informations' itu salah)",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengecek Stok Barang di Toko",
                lines: vec![
                    DialogueLine {
                        speaker: "Supervisor",
                        en: "How much milk do we have left in the chiller?",
                        id: "Berapa banyak susu yang tersisa di lemari pendingin?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "We only have a few cartons left, maybe five or six.",
                        id: "Kita cuma punya beberapa karton tersisa, mungkin lima atau enam.",
                    },
                    DialogueLine {
                        speaker: "Supervisor",
                        en: "Okay, please restock a lot of bottles before the evening rush.",
                        id: "Oke, tolong isi ulang banyak botol sebelum jam ramai sore nanti.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I need many informations.",
                    right: "I need a lot of information. / some information.",
                    reason: "'Information' adalah uncountable noun (tidak bisa dijamakkan dengan -s).",
                },
                MistakeItem {
                    wrong: "Wait for me a hour.",
                    right: "Wait for me an hour.",
                    reason: "Huruf 'h' pada 'hour' tidak dibaca (dibaca 'auer'), sehingga memakai 'an'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih frasa yang paling tepat:",
                    options: vec![
                        "an university",
                        "a hour",
                        "an honest person",
                        "much apples",
                    ],
                    answer_index: 2,
                    explanation: "'Honest' dibaca 'onest' (bunyi vokal 'o'), sehingga memakai artikel 'an'.",
                },
            ],
        },
        Chapter {
            id: 6,
            part: "Bagian II • Waktu & Struktur Kalimat",
            number_label: "Bab 06",
            title: "Adjectives, Adverbs & Tingkat Perbandingan",
            subtitle: "Cara mendeskripsikan benda dengan detail, membedakan kata sifat vs kata keterangan, dan membandingkan dua hal.",
            level: "Menengah",
            read_minutes: 8,
            core_analogy: "Di bahasa Indonesia kita menyebut bendanya dulu baru sifatnya ('burger besar'). Di bahasa Inggris, sifatnya selalu maju ke depan membungkus bendanya ('big burger').",
            sections: vec![
                SectionBlock {
                    heading: "1. Membandingkan Dua Hal (Comparative) & Paling (Superlative)",
                    paragraphs: vec![
                        "Untuk membandingkan dua hal, perhatikan jumlah suku kata (ketukan suara) pada kata sifatnya:",
                    ],
                    bullets: vec![
                        "Kata pendek (1 suku kata) → tambah -er + than: cheap → cheaper than (lebih murah dari), fast → faster than.",
                        "Kata panjang (2+ suku kata) → pakai more + kata sifat + than: expensive → more expensive than (lebih mahal dari), comfortable → more comfortable than.",
                        "Paling / Ter- (Superlative) → wajib diawali 'the': the cheapest (paling murah), the most popular (paling populer).",
                        "Pengecualian wajib: good → better → the best | bad → worse → the worst.",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Rumus Perbandingan",
                            formula: "A + is + [Adjective-er / more Adjective] + than + B",
                            note: "Contoh: Coding on a PC is faster than coding on a phone.",
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Tabel Tingkat Perbandingan Kata Sifat",
                    headers: vec!["Kata Dasar", "Lebih ... (Comparative)", "Paling ... (Superlative)", "Arti"],
                    rows: vec![
                        vec!["big", "bigger than", "the biggest", "besar"],
                        vec!["cheap", "cheaper than", "the cheapest", "murah"],
                        vec!["easy", "easier than", "the easiest", "mudah"],
                        vec!["expensive", "more expensive than", "the most expensive", "mahal"],
                        vec!["good", "better than", "the best", "bagus / baik"],
                        vec!["bad", "worse than", "the worst", "buruk"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "This beef burger is much better than the one we ate last week.",
                    phonetic: "dhis biif ber-ger is mach be-ter dhan dhe wan wi eit last wiik",
                    id: "Burger daging sapi ini jauh lebih enak daripada yang kita makan minggu lalu.",
                    context: "Memakai 'better than' (bukan 'more good')",
                },
                ExampleSentence {
                    en: "Rust runs super fast and uses very little memory.",
                    phonetic: "rast ranz su-per fast end yu-zez ve-ri li-tel me-mo-ri",
                    id: "Rust berjalan sangat cepat dan memakai sangat sedikit memori.",
                    context: "'Fast' tetap 'fast' (tidak ada kata 'fastly')",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Memilih Paket Menu Promo",
                lines: vec![
                    DialogueLine {
                        speaker: "Andi",
                        en: "Which combo is better value, Combo A or Combo B?",
                        id: "Paket mana yang lebih hemat, Paket A atau Paket B?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Combo B is slightly more expensive, but the portion is much bigger.",
                        id: "Paket B sedikit lebih mahal, tapi porsinya jauh lebih besar.",
                    },
                    DialogueLine {
                        speaker: "Andi",
                        en: "Let's get Combo B then. It sounds like the best deal!",
                        id: "Kalau begitu kita ambil Paket B saja. Kedengarannya penawaran terbaik!",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "This phone is more cheaper than that one.",
                    right: "This phone is cheaper than that one.",
                    reason: "Jangan menggabungkan 'more' dengan akhiran '-er' sekaligus.",
                },
                MistakeItem {
                    wrong: "He speaks English very good.",
                    right: "He speaks English very well.",
                    reason: "Untuk menjelaskan cara melakukan kata kerja ('speaks'), gunakan adverb 'well', bukan 'good'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Bentuk perbandingan yang tepat untuk 'good' adalah:",
                    options: vec!["gooder than", "more good than", "better than", "the better"],
                    answer_index: 2,
                    explanation: "'Good' berubah secara tidak beraturan menjadi 'better than' (lebih baik dari).",
                },
            ],
        },
        Chapter {
            id: 7,
            part: "Bagian II • Waktu & Struktur Kalimat",
            number_label: "Bab 07",
            title: "Trik Piramida Preposisi: IN, ON, AT",
            subtitle: "Cara visual agar tidak pernah tertukar lagi saat menyebut jam, hari, tanggal, nama jalan, maupun kota.",
            level: "Dasar - Menengah",
            read_minutes: 7,
            core_analogy: "Bayangkan piramida terbalik: bagian atas paling LEBAR/UMUM pakai IN (bulan, tahun, kota, negara), bagian tengah lebih SPESIFIK pakai ON (hari, tanggal, nama jalan), dan ujung bawah paling TAJAM/PRESISI pakai AT (jam tepat, alamat lengkap bernomor).",
            sections: vec![
                SectionBlock {
                    heading: "1. Aturan Piramida Terbalik IN – ON – AT",
                    paragraphs: vec![
                        "Satu logika yang sama berlaku untuk WAKTU maupun TEMPAT: makin luas cakupannya pakai IN, makin sempit dan presisi pakai AT.",
                    ],
                    bullets: vec![
                        "IN (Luas / Umum): in 2026, in December, in the morning | in Indonesia, in Semarang, in my room.",
                        "ON (Sedang / Permukaan / Hari): on Monday, on December 7th, on my birthday | on Anjasmoro Street, on the table, on my phone.",
                        "AT (Titik Presisi / Jam): at 7:00 AM, at noon, at night | at the store, at the bus stop, at 123 Main Street.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Ringkasan Piramida IN – ON – AT",
                    headers: vec!["Preposisi", "Untuk Waktu", "Untuk Tempat"],
                    rows: vec![
                        vec!["IN (Umum)", "in 2026, in October, in the evening", "in Semarang, in Java, in a box"],
                        vec!["ON (Spesifik)", "on Friday, on 17 August, on weekends", "on Sudirman Street, on the 2nd floor"],
                        vec!["AT (Presisi)", "at 06:30 AM, at midnight, at lunch time", "at Alfamart, at home, at the airport"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "My morning shift starts at 6:00 AM on Monday.",
                    phonetic: "mai mor-ning shift starts et siks ei-em on man-dei",
                    id: "Shift pagi saya mulai pukul 06.00 pagi pada hari Senin.",
                    context: "Jam pakai 'at', hari pakai 'on'",
                },
                ExampleSentence {
                    en: "I live in Semarang, right on Anjasmoro Raya Street.",
                    phonetic: "ai liv in Se-ma-rang, rait on An-jas-mo-ro Ra-ya Striit",
                    id: "Saya tinggal di Semarang, tepatnya di Jalan Anjasmoro Raya.",
                    context: "Nama kota pakai 'in', nama jalan tanpa nomor pakai 'on'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membuat Janji Ketemuan",
                lines: vec![
                    DialogueLine {
                        speaker: "Rizal",
                        en: "When shall we meet up tomorrow?",
                        id: "Kapan kita ketemuan besok?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Let's meet at 4:30 PM at the coffee shop on Pamularsih Street.",
                        id: "Ayo ketemu jam 4.30 sore di kedai kopi di Jalan Pamularsih.",
                    },
                    DialogueLine {
                        speaker: "Rizal",
                        en: "Deal! See you in the afternoon.",
                        id: "Sip! Sampai ketemu sore nanti.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "See you in Monday at 8 PM.",
                    right: "See you on Monday at 8 PM.",
                    reason: "Semua nama hari (Monday–Sunday) wajib memakai 'on', bukan 'in'.",
                },
                MistakeItem {
                    wrong: "I arrived at Semarang yesterday.",
                    right: "I arrived in Semarang yesterday.",
                    reason: "Untuk kota besar atau negara setelah 'arrive', gunakan 'in'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi: 'The meeting begins ___ 9:00 AM ___ Friday.'",
                    options: vec!["in / on", "at / on", "on / at", "at / in"],
                    answer_index: 1,
                    explanation: "Jam tepat memakai 'at', sedangkan nama hari memakai 'on'.",
                },
            ],
        },
        Chapter {
            id: 8,
            part: "Bagian II • Waktu & Struktur Kalimat",
            number_label: "Bab 08",
            title: "Merangkai Kalimat Panjang dengan Conjunctions & If",
            subtitle: "Berhenti bicara dengan kalimat pendek yang terputus-putus. Sambung idemu secara alami seperti penutur asli.",
            level: "Menengah",
            read_minutes: 9,
            core_analogy: "Kata penghubung (conjunctions) adalah engsel pintu. Tanpa engsel, dua papan kalimat hanya berdiri terpisah; dengan engsel yang tepat, ceritamu terbuka mulus dari awal sampai akhir.",
            sections: vec![
                SectionBlock {
                    heading: "1. Kata Penghubung Harian Paling Penting",
                    paragraphs: vec![
                        "Gunakan kata-kata berikut untuk menghubungkan sebab-akibat, pertentangan, dan urutan waktu:",
                    ],
                    bullets: vec![
                        "And (dan) / But (tetapi) / Or (atau) / So (jadi).",
                        "Although / Even though (meskipun): Although it was raining, I still went to work.",
                        "However (namun / akan tetapi — biasanya di awal kalimat baru): The laptop is pricey. However, the performance is amazing.",
                        "While (sementara / selagi): I listen to music while I clean my room.",
                        "Before (sebelum) / After (setelah): Wash your hands before you eat.",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Kalimat Pengandaian Nyata (If Conditional Type 1)",
                            formula: "If + Simple Present, Subject + will + Verb 1",
                            note: "Contoh: If you practice every day, you will speak fluently.",
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kapan Memakai Although vs But vs Because",
                    headers: vec!["Kata", "Hubungan Logika", "Contoh Kalimat"],
                    rows: vec![
                        vec!["Because", "Sebab → Akibat", "I saved money because I want to invest in stocks."],
                        vec!["So", "Sebab → Maka Akibat", "I want to invest, so I save money every month."],
                        vec!["Although", "Pertentangan di depan", "Although I am tired, I still study English for 15 minutes."],
                        vec!["If", "Syarat & Hasil", "If I finish early, I will deploy the website tonight."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "If you keep learning step by step, English will feel much easier.",
                    phonetic: "if yu kiip ler-ning step bai step, ing-glish wil fiil mach i-zi-er",
                    id: "Jika kamu terus belajar selangkah demi selangkah, bahasa Inggris akan terasa jauh lebih mudah.",
                    context: "Kalimat syarat & hasil yang realistis",
                },
                ExampleSentence {
                    en: "Even though the shift was busy, everything went smoothly.",
                    phonetic: "i-ven dhou dhe shift woz bi-zi, ev-ri-thing went smuuth-li",
                    id: "Meskipun shift tadi sibuk, semuanya berjalan lancar.",
                    context: "'Even though' memberi penekanan lebih kuat dari 'although'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Diskusi Rencana Belajar & Proyek",
                lines: vec![
                    DialogueLine {
                        speaker: "Fajar",
                        en: "How do you manage to work full-time and still build apps?",
                        id: "Gimana caramu tetap bisa kerja penuh waktu tapi masih bikin aplikasi?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Although I only have one free hour at night, I use it consistently.",
                        id: "Meskipun aku cuma punya satu jam luang di malam hari, aku memakainya secara konsisten.",
                    },
                    DialogueLine {
                        speaker: "Fajar",
                        en: "That makes sense. If I manage my time better, I can finish my project too.",
                        id: "Masuk akal. Kalau aku mengatur waktuku lebih baik, aku juga bisa menyelesaikan proyekku.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Although it is expensive, but I will buy it.",
                    right: "Although it is expensive, I will buy it. / It is expensive, but I will buy it.",
                    reason: "Pilih salah satu saja: pakai 'Although' di depan ATAU 'but' di tengah, jangan keduanya bersamaan.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi kalimat: 'If it rains tonight, we ___ at home.'",
                    options: vec!["stayed", "will stay", "staying", "are stay"],
                    answer_index: 1,
                    explanation: "Pola If Type 1: If + Simple Present ('rains'), diikuti hasil masa depan ('will stay').",
                },
            ],
        },
        Chapter {
            id: 9,
            part: "Bagian III • Percakapan Nyata & Kefasihan",
            number_label: "Bab 09",
            title: "Percakapan Sehari-hari: Restoran, Belanja & Lingkungan Kerja",
            subtitle: "Kumpulan kalimat siap pakai untuk transaksi nyata, melayani pelanggan asing, dan obrolan ringan.",
            level: "Menengah - Mahir",
            read_minutes: 10,
            core_analogy: "Dalam percakapan nyata, kelancaran bukan berarti memakai kata-kata sastra yang rumit, melainkan memilih frasa pendek yang jelas, ramah, dan langsung ke inti maksud.",
            sections: vec![
                SectionBlock {
                    heading: "1. Situasi Ritel & Melayani Pelanggan (Store / Cashier)",
                    paragraphs: vec![
                        "Jika ada turis atau pelanggan berbahasa Inggris datang ke toko, cukup kuasai 5 kalimat ramah ini untuk menangani seluruh transaksi dari awal hingga selesai:",
                    ],
                    bullets: vec![
                        "Menyapa: 'Hi, welcome! Let me know if you need help finding anything.'",
                        "Menanyakan kebutuhan: 'Are you looking for anything specific today?'",
                        "Menjelaskan promo: 'This item is on promo today — buy two, get one free.'",
                        "Saat pembayaran: 'Your total is fifty thousand rupiah. Would you like a bag?'",
                        "Penutup ramah: 'Here is your receipt. Thank you and have a great day!'",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Situasi Memesan Makanan di Restoran atau Kafe",
                    paragraphs: vec![
                        "Saat memesan di luar negeri atau restoran internasional, gunakan pola berikut agar terdengar natural:",
                    ],
                    bullets: vec![
                        "Tanya rekomendasi: 'What is your most popular menu here?'",
                        "Kustomisasi pesanan: 'Can I have the burger without onions, with extra cheese?'",
                        "Makan di tempat atau bungkus: 'For here, please.' (makan di tempat) / 'To go, please.' (bungkus).",
                        "Minta tagihan: 'Excuse me, could we get the bill, please?'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kamus Mini Transaksi & Restoran",
                    headers: vec!["Frasa Bahasa Inggris", "Arti & Konteks"],
                    rows: vec![
                        vec!["For here or to go?", "Makan di tempat atau dibungkus?"],
                        vec!["Out of stock", "Stok barang habis"],
                        vec!["Keep the change", "Ambil saja kembaliannya"],
                        vec!["Do you have a smaller bill?", "Apakah ada uang pecahan lebih kecil?"],
                        vec!["It's on the house", "Gratis dari restoran/toko"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Excuse me, where can I find cold drinks and snacks?",
                    phonetic: "eks-kyuuz mi, wer ken ai faind kould drinks end sneks",
                    id: "Permisi, di sebelah mana saya bisa menemukan minuman dingin dan camilan?",
                    context: "Menanyakan rak produk di toko",
                },
                ExampleSentence {
                    en: "Sorry, that item is currently out of stock, but we have a similar brand.",
                    phonetic: "so-ri, dhat ai-tem iz ka-rent-li aut ov stok, bat wi hav e si-mi-ler brend",
                    id: "Maaf, barang itu sedang kosong stoknya, tapi kami punya merek serupa.",
                    context: "Menawarkan alternatif saat stok habis",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Pelanggan Asing Bertanya Produk di Minimarket",
                lines: vec![
                    DialogueLine {
                        speaker: "Tourist",
                        en: "Excuse me, do you sell local SIM cards or top-up vouchers here?",
                        id: "Permisi, apakah di sini menjual kartu SIM lokal atau voucher isi ulang?",
                    },
                    DialogueLine {
                        speaker: "Staff",
                        en: "Yes, we sell data top-up vouchers right here at the counter. Which provider do you use?",
                        id: "Ya, kami menjual voucher isi ulang data di kasir ini. Anda pakai operator apa?",
                    },
                    DialogueLine {
                        speaker: "Tourist",
                        en: "Telkomsel, please. How much is the 10 gigabyte package?",
                        id: "Telkomsel, tolong. Berapa harga paket 10 gigabyte?",
                    },
                    DialogueLine {
                        speaker: "Staff",
                        en: "It is forty-five thousand rupiah. Please type your phone number on this screen.",
                        id: "Harganya empat puluh lima ribu rupiah. Silakan ketik nomor HP Anda di layar ini.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Take away or eat here? (terlalu kaku)",
                    right: "For here or to go?",
                    reason: "'For here or to go?' adalah ungkapan paling standar dan natural di seluruh dunia.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Jika kamu ingin makananmu dibungkus untuk dibawa pulang, kamu menjawab:",
                    options: vec!["For here, please.", "To go, please.", "Take out me.", "Go food please."],
                    answer_index: 1,
                    explanation: "'To go, please' berarti dibungkus untuk dibawa pergi.",
                },
            ],
        },
        Chapter {
            id: 10,
            part: "Bagian III • Percakapan Nyata & Kefasihan",
            number_label: "Bab 10",
            title: "Phrasal Verbs & Idiom Populer Native Speaker",
            subtitle: "Memahami gabungan kata kerja yang sering muncul di film, YouTube, dan obrolan santai tapi maknanya berbeda dari terjemahan kata per kata.",
            level: "Menengah - Mahir",
            read_minutes: 9,
            core_analogy: "Phrasal verb itu seperti resep masakan: 'give' (memberi) + 'up' (ke atas) kalau dicampur tidak berarti 'memberi ke atas', melainkan 'menyerah'!",
            sections: vec![
                SectionBlock {
                    heading: "1. 8 Phrasal Verbs Wajib Tahu",
                    paragraphs: vec![
                        "Penutur asli lebih suka memakai phrasal verbs daripada kata kerja formal karena terdengar jauh lebih akrab dan hidup.",
                    ],
                    bullets: vec![
                        "Figure out = menemukan solusi / memahami: 'I finally figured out the bug in my code!'",
                        "Run out of = kehabisan: 'We ran out of coffee beans.'",
                        "Look forward to = sangat menantikan: 'I look forward to hearing from you.'",
                        "Hang out = nongkrong / main bareng: 'Let's hang out this Sunday.'",
                        "Pick up = menjemput / mengambil: 'I will pick you up at 7.'",
                        "Give up = menyerah: 'Never give up on your dreams.'",
                        "Turn on / Turn off = menyalakan / mematikan: 'Turn off the lights before sleeping.'",
                        "Set up = menyiapkan / mengatur: 'I am setting up my server on Termux.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Idiom Harian & Artinya yang Sebenarnya",
                    headers: vec!["Idiom", "Arti Sebenarnya", "Contoh Kalimat"],
                    rows: vec![
                        vec!["Piece of cake", "Sangat mudah", "That quiz was a piece of cake!"],
                        vec!["Break a leg", "Semoga sukses!", "You have an interview today? Break a leg!"],
                        vec!["Call it a day", "Menyudahi pekerjaan hari ini", "It's 10 PM, let's call it a day."],
                        vec!["Under the weather", "Sedang kurang enak badan", "I feel a bit under the weather today."],
                        vec!["Once in a blue moon", "Sangat jarang terjadi", "I only eat fast food once in a blue moon."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "It took me two hours, but I finally figured out how to deploy Rust on Vercel.",
                    phonetic: "it tuk mi tu au-erz, bat ai fai-na-li fi-gerd aut hau tu di-ploi rast on ver-sel",
                    id: "Butuh dua jam, tapi akhirnya saya berhasil memecahkan cara deploy Rust di Vercel.",
                    context: "'Figure out' = berhasil memahami/memecahkan masalah",
                },
                ExampleSentence {
                    en: "We have been coding for five hours—let's call it a day and get some food.",
                    phonetic: "wi hav biin ko-ding for faiv au-erz—lets kol it e dei end get sam fuud",
                    id: "Kita sudah ngoding lima jam—ayo udahan hari ini dan cari makan.",
                    context: "'Call it a day' = menyudahi aktivitas hari ini",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Berhasil Memperbaiki Error Program",
                lines: vec![
                    DialogueLine {
                        speaker: "Kevin",
                        en: "Did you fix that server error yet, or are you going to give up?",
                        id: "Sudah berhasil perbaiki error server tadi, atau kamu mau menyerah?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "No way! I just figured it out. It was just a missing comma in the JSON config.",
                        id: "Nggak mungkin! Aku baru saja nemu solusinya. Ternyata cuma kurang tanda koma di konfigurasi JSON.",
                    },
                    DialogueLine {
                        speaker: "Kevin",
                        en: "Haha, classic! Now let's call it a day and hang out.",
                        id: "Haha, klasik! Sekarang ayo kita udahan hari ini dan nongkrong.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I look forward to meet you.",
                    right: "I look forward to meeting you.",
                    reason: "Setelah frasa 'look forward to', kata kerja wajib berbentuk Verb-ing.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Jika temanmu berkata 'That exam was a piece of cake!', apa maksudnya?",
                    options: vec![
                        "Ujiannya tentang cara membuat kue.",
                        "Ujiannya sangat mudah.",
                        "Dia lapar saat ujian.",
                        "Ujiannya sangat sulit.",
                    ],
                    answer_index: 1,
                    explanation: "'A piece of cake' adalah idiom populer yang artinya sesuatu yang sangat mudah dilakukan.",
                },
            ],
        },
        Chapter {
            id: 11,
            part: "Bagian III • Percakapan Nyata & Kefasihan",
            number_label: "Bab 11",
            title: "Reading Comprehension: Bacaan Cerita & Teknologi",
            subtitle: "Melatih pemahaman membaca teks panjang melalui cerita inspiratif dan artikel ringan dengan konteks nyata.",
            level: "Menengah - Mahir",
            read_minutes: 11,
            core_analogy: "Saat membaca teks bahasa Inggris panjang, jangan berhenti setiap kali bertemu satu kata asing. Tangkap dulu ide utama satu paragraf dari konteks kalimat di sekitarnya, baru cek kosakata kunci.",
            sections: vec![
                SectionBlock {
                    heading: "Bacaan 1 • Building Big Dreams from a Small Room",
                    paragraphs: vec![
                        "Every evening after finishing his retail shift in Semarang, Haikal returns to his small boarding room, makes a cup of hot tea, and opens his smartphone. While many people use their phones only for scrolling social media, he turns his Android device into a portable coding workstation using Termux.",
                        "At first, writing Python scripts and Rust servers on a small screen felt challenging. Sometimes a single missing bracket caused confusing compiler errors. However, instead of giving up, he read documentation carefully, tested small pieces of code, and celebrated every tiny breakthrough.",
                        "Within a few months, those quiet late-night sessions turned into real web applications—from personal finance trackers to interactive digital books deployed on the cloud. His story proves that consistency matters far more than having expensive equipment.",
                    ],
                    bullets: vec![
                        "Portable workstation = stasiun kerja portabel.",
                        "Challenging = menantang.",
                        "Breakthrough = terobosan / kemajuan penting.",
                        "Consistency matters far more = konsistensi jauh lebih penting.",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "Terjemahan & Analisis Bacaan",
                    paragraphs: vec![
                        "Setiap sore setelah menyelesaikan shift ritelnya di Semarang, Haikal kembali ke kamar kosnya yang kecil, membuat secangkir teh hangat, dan membuka ponsel pintarnya. Sementara banyak orang memakai ponsel hanya untuk menggulir media sosial, ia mengubah perangkat Android-nya menjadi ruang kerja pemrograman portabel menggunakan Termux.",
                        "Pada awalnya, menulis skrip Python dan server Rust di layar kecil terasa menantang. Terkadang satu tanda kurung yang hilang memicu pesan error kompiler yang membingungkan. Namun, alih-alih menyerah, ia membaca dokumentasi dengan teliti, menguji potongan kode kecil, dan merayakan setiap kemajuan kecil.",
                        "Dalam beberapa bulan, sesi malam yang tenang itu berubah menjadi aplikasi web nyata—mulai dari pencatat keuangan pribadi hingga buku digital interaktif yang di-deploy ke cloud. Kisahnya membuktikan bahwa konsistensi jauh lebih penting daripada memiliki peralatan mahal.",
                    ],
                    bullets: vec![],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kosakata Penting dari Bacaan",
                    headers: vec!["Kata / Frasa", "Jenis Kata", "Arti"],
                    rows: vec![
                        vec!["return", "Verb", "kembali"],
                        vec!["instead of", "Preposition", "alih-alih / daripada"],
                        vec!["carefully", "Adverb", "dengan teliti / hati-hati"],
                        vec!["tiny", "Adjective", "sangat kecil"],
                        vec!["prove", "Verb", "membuktikan"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Consistency matters far more than having expensive equipment.",
                    phonetic: "kon-sis-ten-si ma-terz far mor dhan ha-ving eks-pen-siv i-kwip-ment",
                    id: "Konsistensi jauh lebih penting daripada memiliki peralatan mahal.",
                    context: "Kalimat inti dari bacaan",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Berdiskusi Tentang Isi Bacaan",
                lines: vec![
                    DialogueLine {
                        speaker: "Tutor",
                        en: "What is the main message of the story you just read?",
                        id: "Apa pesan utama dari cerita yang baru saja kamu baca?",
                    },
                    DialogueLine {
                        speaker: "Student",
                        en: "It shows that if you practice consistently every day, you can build great projects even with simple tools.",
                        id: "Cerita itu menunjukkan bahwa jika kamu berlatih konsisten tiap hari, kamu bisa membuat proyek hebat bahkan dengan alat sederhana.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Instead of give up, he kept trying.",
                    right: "Instead of giving up, he kept trying.",
                    reason: "Setelah 'instead of', kata kerja harus menggunakan bentuk Verb-ing ('giving up').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Berdasarkan bacaan di atas, apa yang membuat proyek-proyek tersebut berhasil terwujud?",
                    options: vec![
                        "Membeli komputer paling mahal.",
                        "Konsistensi berlatih setiap hari meski dengan perangkat sederhana.",
                        "Menghindari semua error sejak hari pertama.",
                        "Berhenti bekerja sepenuhnya.",
                    ],
                    answer_index: 1,
                    explanation: "Paragraf terakhir menegaskan bahwa konsistensi jauh lebih penting daripada peralatan mahal.",
                },
            ],
        },
        Chapter {
            id: 12,
            part: "Bagian III • Percakapan Nyata & Kefasihan",
            number_label: "Bab 12",
            title: "Cheat Sheet Anti-Salah & Rutinitas Latihan Harian",
            subtitle: "Kumpulan koreksi kebiasaan bahasa Inggris orang Indonesia (Indonesianisms) serta panduan 15 menit sehari agar lancar bicara.",
            level: "Semua Level",
            read_minutes: 8,
            core_analogy: "Belajar bahasa itu seperti melatih otot di gym: 15 menit latihan aktif bersuara setiap hari jauh lebih efektif daripada membaca teori 3 jam tapi hanya seminggu sekali.",
            sections: vec![
                SectionBlock {
                    heading: "1. Rutinitas 15 Menit Sehari (Metode Shadowing & Monolog)",
                    paragraphs: vec![
                        "Kamu tidak butuh partner bule untuk melatih kelancaran lidah. Terapkan tiga langkah harian ini:",
                    ],
                    bullets: vec![
                        "5 Menit Shadowing: Putar tombol audio di buku ini, lalu tirukan intonasi dan kecepatannya secara lantang.",
                        "5 Menit Narasi Harian: Ceritakan apa yang sedang kamu lakukan dengan suara keras ('I am walking to the store. Today the weather is quite hot.').",
                        "5 Menit Rekap Sebelum Tidur: Sebutkan 3 kalimat tentang kejadian hari ini memakai Simple Past ('Today I worked shift 1, ate a delicious burger, and learned 5 new English phrases.').",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "7 Kebiasaan Salah Orang Indonesia vs Bentuk Native yang Benar",
                    headers: vec!["❌ Sering Diucapkan", "✅ Seharusnya", "Catatan"],
                    rows: vec![
                        vec!["Thanks before.", "Thanks in advance.", "'Thanks before' tidak dikenal di bahasa Inggris."],
                        vec!["I am boring.", "I am bored.", "'Boring' = membosankan; 'Bored' = merasa bosan."],
                        vec!["What is your job? (terlalu kaku)", "What do you do for a living?", "Cara sopan menanyakan pekerjaan."],
                        vec!["I ever go to Bali.", "I have been to Bali.", "Gunakan Present Perfect untuk pengalaman."],
                        vec!["Wait a minute, I want to toilet.", "Excuse me, I need to use the restroom.", "Lebih sopan dan natural."],
                        vec!["Please repeat again.", "Could you say that again, please?", "'Repeat' sudah berarti mengulang, tidak perlu 'again'."],
                        vec!["My body is not delicious.", "I am not feeling well.", "Jangan terjemahkan 'tidak enak badan' kata per kata."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Thanks in advance for your help! I really appreciate it.",
                    phonetic: "thenks in ed-vans for yor help! ai ri-li e-pri-shi-eit it",
                    id: "Terima kasih sebelumnya atas bantuanmu! Saya sangat menghargainya.",
                    context: "Pengganti 'Thanks before' yang benar",
                },
                ExampleSentence {
                    en: "I am a bit bored, so I am going to practice speaking English.",
                    phonetic: "ai em e bit bord, so ai em go-ing tu prak-tis spi-king ing-glish",
                    id: "Saya agak bosan, jadi saya mau latihan berbicara bahasa Inggris.",
                    context: "Memakai 'bored' (merasa bosan), bukan 'boring'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Penutup Buku — Siap Mempraktikkan Setiap Hari",
                lines: vec![
                    DialogueLine {
                        speaker: "Mentor",
                        en: "Congratulations on finishing all twelve chapters of this book!",
                        id: "Selamat telah menyelesaikan seluruh dua belas bab buku ini!",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Thank you! Everything feels much clearer now. I will practice speaking every day.",
                        id: "Terima kasih! Semuanya terasa jauh lebih jelas sekarang. Saya akan latihan bicara setiap hari.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "This movie is very bored.",
                    right: "This movie is very boring.",
                    reason: "Filmnya yang membuat bosan (sifat benda → -ing), sedangkan penontonnya yang merasa bosan (perasaan orang → -ed).",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Bagaimana cara yang tepat mengatakan 'Terima kasih sebelumnya' dalam email atau chat?",
                    options: vec!["Thanks before.", "Thank you first.", "Thanks in advance.", "Before thank you."],
                    answer_index: 2,
                    explanation: "'Thanks in advance' adalah ungkapan baku dan sopan yang digunakan secara internasional.",
                },
            ],
        },
    ]
}
