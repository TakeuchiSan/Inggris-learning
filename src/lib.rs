use serde::Serialize;
use serde_json::json;

#[derive(Serialize, Clone)]
pub struct TocItem {
    pub id: usize,
    pub part: String,
    pub number_label: String,
    pub title: String,
    pub subtitle: String,
    pub level: String,
    pub read_minutes: u8,
}

#[derive(Serialize, Clone)]
pub struct FormulaBox {
    pub label: String,
    pub formula: String,
    pub note: String,
}

#[derive(Serialize, Clone)]
pub struct SectionBlock {
    pub heading: String,
    pub paragraphs: Vec<String>,
    pub bullets: Vec<String>,
    pub formulas: Vec<FormulaBox>,
}

#[derive(Serialize, Clone)]
pub struct TableBlock {
    pub title: String,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Serialize, Clone)]
pub struct ExampleSentence {
    pub en: String,
    pub phonetic: String,
    pub id: String,
    pub context: String,
}

#[derive(Serialize, Clone)]
pub struct DialogueLine {
    pub speaker: String,
    pub en: String,
    pub id: String,
}

#[derive(Serialize, Clone)]
pub struct DialogueBlock {
    pub scenario: String,
    pub lines: Vec<DialogueLine>,
}

#[derive(Serialize, Clone)]
pub struct MistakeItem {
    pub wrong: String,
    pub right: String,
    pub reason: String,
}

#[derive(Serialize, Clone)]
pub struct QuizItem {
    pub question: String,
    pub options: Vec<String>,
    pub answer_index: usize,
    pub explanation: String,
}

#[derive(Serialize, Clone)]
pub struct Chapter {
    pub id: usize,
    pub part: String,
    pub number_label: String,
    pub title: String,
    pub subtitle: String,
    pub level: String,
    pub read_minutes: u8,
    pub core_analogy: String,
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
    pub number_label: String,
    pub chapter_title: String,
    pub match_type: String,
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
                part: c.part.clone(),
                number_label: c.number_label.clone(),
                title: c.title.clone(),
                subtitle: c.subtitle.clone(),
                level: c.level.clone(),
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
                    number_label: ch.number_label.clone(),
                    chapter_title: ch.title.clone(),
                    match_type: "Konsep Utama".into(),
                    snippet: ch.core_analogy.chars().take(150).collect::<String>() + "...",
                });
            }

            for sec in &ch.sections {
                if sec.heading.to_lowercase().contains(&keyword) {
                    hits.push(SearchHit {
                        chapter_id: ch.id,
                        number_label: ch.number_label.clone(),
                        chapter_title: ch.title.clone(),
                        match_type: "Sub-Bab".into(),
                        snippet: sec.heading.clone(),
                    });
                }
                for p in &sec.paragraphs {
                    if p.to_lowercase().contains(&keyword) {
                        hits.push(SearchHit {
                            chapter_id: ch.id,
                            number_label: ch.number_label.clone(),
                            chapter_title: ch.title.clone(),
                            match_type: "Penjelasan".into(),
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
                        number_label: ch.number_label.clone(),
                        chapter_title: ch.title.clone(),
                        match_type: "Contoh Kalimat".into(),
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
                        number_label: ch.number_label.clone(),
                        chapter_title: ch.title.clone(),
                        match_type: "Koreksi Umum".into(),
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
            part: "Bagian I • Fondasi Tata Bahasa".into(),
            number_label: "Bab 01".into(),
            title: "Cara Kerja Kalimat & Pronouns".into(),
            subtitle: "Memahami pola pikir bahasa Inggris, kata ganti orang, dan rahasia penggunaan To Be (am, is, are).".into(),
            level: "Dasar".into(),
            read_minutes: 7,
            core_analogy: "Bayangkan setiap kalimat bahasa Inggris seperti kereta api: wajib memiliki LOKOMOTIF (Kata Kerja / Verb). Jika di kalimat itu tidak ada aktivitas fisik seperti makan atau berlari, kita harus memasang lokomotif cadangan bernama TO BE (am, is, are) agar kalimatnya sah secara tata bahasa.".into(),
            sections: vec![
                SectionBlock {
                    heading: "1. Mengapa Kalimat Bahasa Inggris Butuh 'To Be'?".into(),
                    paragraphs: vec![
                        "Dalam bahasa Indonesia, kita bisa langsung berkata 'Saya lapar' atau 'Dia di rumah' tanpa kata penghubung di tengah. Di bahasa Inggris, kalimat tanpa kata kerja dianggap rusak atau belum selesai.".into(),
                        "Oleh karena itu, kalimat dibagi menjadi dua jalur besar: Kalimat Verbal (memiliki kata kerja aksi seperti eat, work, study, buy) dan Kalimat Nominal (menjelaskan sifat, profesi, kondisi, atau lokasi menggunakan am, is, are).".into(),
                    ],
                    bullets: vec![
                        "Gunakan AM khusus untuk I (Saya) → I am tired (Saya lelah).".into(),
                        "Gunakan IS untuk subjek tunggal: He (dia laki-laki), She (dia perempuan), It (benda/hewan/situasi) → She is a barista.".into(),
                        "Gunakan ARE untuk subjek jamak atau kamu: You, We, They → They are ready.".into(),
                        "JANGAN menggabungkan To Be dengan Verb-1! Salah besar menulis 'I am go' — cukup tulis 'I go'.".into(),
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Jalur 1 • Kalimat Aksi (Verbal)".into(),
                            formula: "Subject + Verb 1 (s/es untuk He/She/It) + Object".into(),
                            note: "Contoh: I drink coffee. / He drinks coffee.".into(),
                        },
                        FormulaBox {
                            label: "Jalur 2 • Kalimat Kondisi/Sifat (Nominal)".into(),
                            formula: "Subject + am / is / are + Kata Sifat / Benda / Tempat".into(),
                            note: "Contoh: The burger is delicious. / We are at the store.".into(),
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Perbedaan Subject, Object, dan Kepemilikan".into(),
                    paragraphs: vec![
                        "Salah satu kesalahan paling umum pemula adalah memakai kata 'I' atau 'He' di bagian belakang kalimat. Padahal dalam bahasa Inggris, posisi pelaku di depan (Subject) berbeda bentuknya dengan sasaran di belakang (Object).".into(),
                    ],
                    bullets: vec![
                        "Subject (Pelaku di depan): I, You, We, They, He, She, It.".into(),
                        "Object (Sasaran di belakang kata kerja/preposisi): me, you, us, them, him, her, it.".into(),
                        "Possessive Adjective (Milik + Kata Benda): my book, your phone, his car, her bag.".into(),
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Peta Lengkap Kata Ganti (Pronouns)".into(),
                    headers: vec!["Subject (Depan)".into(), "Object (Belakang)".into(), "Milik (+ Benda)".into(), "To Be (Sekarang)".into()],
                    rows: vec![
                        vec!["I (Saya)".into(), "me".into(), "my ...".into(), "am".into()],
                        vec!["You (Kamu/Kalian)".into(), "you".into(), "your ...".into(), "are".into()],
                        vec!["We (Kami/Kita)".into(), "us".into(), "our ...".into(), "are".into()],
                        vec!["They (Mereka)".into(), "them".into(), "their ...".into(), "are".into()],
                        vec!["He (Dia laki-laki)".into(), "him".into(), "his ...".into(), "is".into()],
                        vec!["She (Dia perempuan)".into(), "her".into(), "her ...".into(), "is".into()],
                        vec!["It (Benda/Cuaca/Hal)".into(), "it".into(), "its ...".into(), "is".into()],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I like a big burger with extra mozzarella cheese.".into(),
                    phonetic: "ai laik e big ber-ger with eks-tra mot-sa-re-la chiiz".into(),
                    id: "Saya suka burger besar dengan ekstra keju mozzarella.".into(),
                    context: "Kalimat verbal dengan kata kerja 'like'".into(),
                },
                ExampleSentence {
                    en: "The restaurant is very crowded tonight.".into(),
                    phonetic: "dhe res-to-rant is ve-ri krau-ded tu-nait".into(),
                    id: "Restorannya sangat ramai malam ini.".into(),
                    context: "Kalimat nominal memakai 'is' + kata sifat 'crowded'".into(),
                },
                ExampleSentence {
                    en: "Please send the receipt to me on WhatsApp.".into(),
                    phonetic: "pliiz send dhe ri-siit tu mi on wats-ap".into(),
                    id: "Tolong kirim struknya ke saya lewat WhatsApp.".into(),
                    context: "Memakai object 'me' setelah kata 'to'".into(),
                },
                ExampleSentence {
                    en: "He works at a minimarket near my boarding house.".into(),
                    phonetic: "hi werks et e mi-ni-mar-ket nir mai bor-ding haus".into(),
                    id: "Dia bekerja di sebuah minimarket dekat kos saya.".into(),
                    context: "Verb ditambah -s karena subjeknya 'He'".into(),
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Pertemuan Singkat di Kedai Makan".into(),
                lines: vec![
                    DialogueLine {
                        speaker: "Raka".into(),
                        en: "Hi! Are you waiting for someone?".into(),
                        id: "Hai! Apakah kamu sedang menunggu seseorang?".into(),
                    },
                    DialogueLine {
                        speaker: "Haikal".into(),
                        en: "No, I am just ordering dinner. Their burgers are really good.".into(),
                        id: "Tidak, saya cuma memesan makan malam. Burger mereka enak banget.".into(),
                    },
                    DialogueLine {
                        speaker: "Raka".into(),
                        en: "Nice! I usually order pizza, but maybe I will try a burger tonight.".into(),
                        id: "Mantap! Saya biasanya pesan pizza, tapi mungkin malam ini saya coba burger.".into(),
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I am agree with you.".into(),
                    right: "I agree with you.".into(),
                    reason: "'Agree' adalah kata kerja (Verb), jadi tidak boleh didahului 'am'.".into(),
                },
                MistakeItem {
                    wrong: "She very busy today.".into(),
                    right: "She is very busy today.".into(),
                    reason: "'Busy' adalah kata sifat (sibuk), wajib memakai 'is' setelah 'She'.".into(),
                },
                MistakeItem {
                    wrong: "Call I later.".into(),
                    right: "Call me later.".into(),
                    reason: "Posisi di belakang kata kerja wajib memakai bentuk Object ('me'), bukan 'I'.".into(),
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah kalimat yang paling tepat secara tata bahasa?".into(),
                    options: vec![
                        "They is happy today.".into(),
                        "They are happy today.".into(),
                        "They happy today.".into(),
                        "They are work happy.".into(),
                    ],
                    answer_index: 1,
                    explanation: "Subjek 'They' berpasangan dengan 'are' untuk menjelaskan kata sifat 'happy'.".into(),
                },
                QuizItem {
                    question: "Lengkapi kalimat: 'My friend helps ___ every morning.'".into(),
                    options: vec!["I".into(), "my".into(), "me".into(), "am".into()],
                    answer_index: 2,
                    explanation: "Setelah kata kerja 'helps', kita membutuhkan Object pronoun yaitu 'me'.".into(),
                },
            ],
        },
        Chapter {
            id: 2,
            part: "Bagian I • Fondasi Tata Bahasa".into(),
            number_label: "Bab 02".into(),
            title: "5W + 1H, Why & Because, serta Cara Bertanya".into(),
            subtitle: "Kunci bertanya dengan percaya diri dan menjelaskan alasan secara runtut tanpa bingung menyusun kata.".into(),
            level: "Dasar".into(),
            read_minutes: 8,
            core_analogy: "Dalam bahasa Inggris, tanda tanya bukan cuma intonasi di akhir kalimat seperti bahasa Indonesia. Kata bantu (do, does, did, am, is, are, can) harus maju ke depan subjek seperti lampu sein sebelum mobil berbelok.".into(),
            sections: vec![
                SectionBlock {
                    heading: "1. Membedakan Why, Because, dan Because of".into(),
                    paragraphs: vec![
                        "Banyak pembelajar bingung merangkai pertanyaan alasan dan jawabannya. Kuncinya sederhana: 'Why' dipakai untuk menanyakan sebab (Mengapa/Kenapa), sedangkan 'Because' dipakai untuk menjawab dengan kalimat lengkap (Subjek + Kata Kerja).".into(),
                        "Jika setelah kata 'karena' kamu hanya menyebut kata benda tanpa kata kerja (misalnya: karena hujan, karena macet), gunakan 'Because of'.".into(),
                    ],
                    bullets: vec![
                        "Why + kata bantu + subjek + verb? → Why did you wake up late? (Kenapa kamu bangun telat?)".into(),
                        "Because + subjek + verb → Because my alarm didn't ring. (Karena alarmku tidak bunyi.)", into(),
                        "Because of + kata benda → We arrived late because of the heavy rain. (Kami tiba telat karena hujan deras.)", into(),
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Pola Tanya Verbal (Dengan Kata Kerja)".into(),
                            formula: "5W1H + do / does / did + Subject + Verb 1 ?".into(),
                            note: "Contoh: Where do you live? / Why does she look tired?".into(),
                        },
                        FormulaBox {
                            label: "Pola Tanya Nominal (Tanpa Kata Kerja)".into(),
                            formula: "5W1H + am / is / are / was / were + Subject + Keterangan ?".into(),
                            note: "Contoh: Why are you so quiet? / Where is my charger?".into(),
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Enam Kata Tanya Sakti (5W + 1H)".into(),
                    paragraphs: vec![
                        "Menguasai enam kata tanya ini membuka 80% percakapan sehari-hari karena kamu bisa menggali informasi apa pun dari lawan bicara.".into(),
                    ],
                    bullets: vec![
                        "What (Apa) → What do you want to eat? (Kamu mau makan apa?)".into(),
                        "Where (Di mana / Ke mana) → Where are you going? (Kamu mau pergi ke mana?)".into(),
                        "When (Kapan) → When does your shift start? (Kapan shift kerjamu mulai?)".into(),
                        "Who (Siapa) → Who is that guy? (Siapa pria itu?)".into(),
                        "Why (Mengapa) → Why do you learn English? (Mengapa kamu belajar bahasa Inggris?)".into(),
                        "How (Bagaimana / Berapa) → How much is this? (Berapa harga ini?) / How are you? (Apa kabar?)".into(),
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Panduan Cepat Why vs Because vs So".into(),
                    headers: vec!["Kata".into(), "Fungsi".into(), "Contoh Kalimat".into()],
                    rows: vec![
                        vec!["Why".into(), "Menanyakan alasan".into(), "Why are you smiling? (Kenapa kamu senyum-senyum?)".into()],
                        vec!["Because".into(), "Menjelaskan sebab (+ kalimat)".into(), "I am happy because I passed the test.".into()],
                        vec!["Because of".into(), "Menjelaskan sebab (+ benda)".into(), "The store is closed because of a power outage.".into()],
                        vec!["So".into(), "Menyatakan akibat (Jadi/Maka)".into(), "I was hungry, so I bought a burger.".into()],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Why do you like learning programming on your phone?".into(),
                    phonetic: "wai du yu laik ler-ning pro-gra-ming on yor foun".into(),
                    id: "Kenapa kamu suka belajar pemrograman di HP kamu?".into(),
                    context: "Memakai 'Why do you...' untuk menanyakan kebiasaan".into(),
                },
                ExampleSentence {
                    en: "Because I can practice coding anywhere, even during my break.".into(),
                    phonetic: "bi-koz ai ken prak-tis ko-ding e-ni-wer, i-ven dyu-ring mai breik".into(),
                    id: "Karena saya bisa latihan ngoding di mana saja, bahkan saat jam istirahat.".into(),
                    context: "Menjawab pertanyaan 'Why' secara alami".into(),
                },
                ExampleSentence {
                    en: "How long does it take to get to Semarang city center?".into(),
                    phonetic: "hau long daz it teik tu get tu Se-ma-rang si-ti sen-ter".into(),
                    id: "Berapa lama waktu yang dibutuhkan untuk sampai ke pusat kota Semarang?".into(),
                    context: "Menanyakan durasi perjalanan".into(),
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Bertanya Alasan Saat Jam Istirahat Kerja".into(),
                lines: vec![
                    DialogueLine {
                        speaker: "Dina".into(),
                        en: "Hey, why do you look so sleepy today?".into(),
                        id: "Hei, kenapa kamu kelihatan ngantuk banget hari ini?".into(),
                    },
                    DialogueLine {
                        speaker: "Haikal".into(),
                        en: "Because I stayed up until 2 AM building my Rust web app!".into(),
                        id: "Karena aku begadang sampai jam 2 pagi bikin aplikasi web Rust!".into(),
                    },
                    DialogueLine {
                        speaker: "Dina".into(),
                        en: "No wonder! You should grab a strong coffee before the next shift.".into(),
                        id: "Pantas saja! Kamu sebaiknya beli kopi yang kuat sebelum shift berikutnya.".into(),
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Why you are late?".into(),
                    right: "Why are you late?".into(),
                    reason: "Dalam kalimat tanya, 'are' harus diletakkan sebelum subjek 'you'.".into(),
                },
                MistakeItem {
                    wrong: "I stayed at home because rain.".into(),
                    right: "I stayed at home because of the rain. / because it was raining.".into(),
                    reason: "'Rain' saja adalah kata benda, jadi harus memakai 'because of'.".into(),
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih pertanyaan yang benar untuk menanyakan tempat tinggal:",
                    options: vec![
                        "Where you live?".into(),
                        "Where do you live?".into(),
                        "Where are you live?".into(),
                        "Where does you live?".into(),
                    ],
                    answer_index: 1,
                    explanation: "Karena 'live' adalah kata kerja dan subjeknya 'you', gunakan kata bantu 'do'.".into(),
                },
            ],
        },
        Chapter {
            id: 3,
            part: "Bagian II • Waktu & Struktur Kalimat".into(),
            number_label: "Bab 03".into(),
            title: "5 Tenses Inti untuk 90% Percakapan Nyata".into(),
            subtitle: "Berhenti menghafal 16 rumus sekaligus. Kuasai 5 waktu utama ini dan kamu sudah siap berbicara untuk masa lalu, sekarang, dan masa depan.".into(),
            level: "Dasar - Menengah".into(),
            read_minutes: 10,
            core_analogy: "Dalam bahasa Indonesia, kata 'makan' tidak pernah berubah bentuk—kita cukup menambah kata 'kemarin', 'sedang', 'sudah', atau 'akan'. Di bahasa Inggris, KATA KERJANYA yang berubah seragam sesuai jam terjadinya peristiwa.".into(),
            sections: vec![
                SectionBlock {
                    heading: "1. Lima Mesin Waktu Utama dalam Bahasa Inggris".into(),
                    paragraphs: vec![
                        "Alih-alih pusing dengan 16 tenses akademik, penutur asli (native speakers) dalam obrolan harian hampir selalu berputar di lima pola waktu ini saja.".into(),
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
                            label: "Sedang Terjadi (Present Continuous)".into(),
                            formula: "Subject + am/is/are + Verb-ing".into(),
                            note: "Contoh: She is checking the store inventory right now.".into(),
                        },
                        FormulaBox {
                            label: "Sudah Terjadi (Present Perfect)".into(),
                            formula: "Subject + have/has + Verb 3".into(),
                            note: "Contoh: I have finished my shift. (Saya sudah menyelesaikan shift saya.)".into(),
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Perbedaan 'Will' vs 'Going to' untuk Masa Depan".into(),
                    paragraphs: vec![
                        "Keduanya berarti 'akan', tetapi nuansanya berbeda. Gunakan 'will' untuk keputusan spontan yang baru dipikirkan saat berbicara, atau janji. Gunakan 'going to' untuk rencana yang sudah dipersiapkan sebelumnya.".into(),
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
                    title: "Perbandingan 5 Tenses Utama dalam Satu Kata Kerja (Work / Eat)".into(),
                    headers: vec!["Waktu".into(), "Penanda Waktu".into(), "Contoh Kalimat".into(), "Arti Indonesia".into()],
                    rows: vec![
                        vec!["Simple Present".into(), "every day, usually".into(), "I work in Semarang.".into(), "Saya bekerja di Semarang.".into()],
                        vec!["Present Continuous".into(), "now, right now".into(), "I am working right now.".into(), "Saya sedang bekerja sekarang.".into()],
                        vec!["Simple Past".into(), "yesterday, last night".into(), "I worked overtime yesterday.".into(), "Saya lembur kemarin.".into()],
                        vec!["Present Perfect".into(), "already, just, ever".into(), "I have already eaten.".into(), "Saya sudah makan.".into()],
                        vec!["Simple Future".into(), "tomorrow, next week".into(), "I will rest tomorrow.".into(), "Saya akan istirahat besok.".into()],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I worked the morning shift yesterday, so I went to sleep early.".into(),
                    phonetic: "ai werkt dhe mor-ning shift yes-ter-dei, so ai went tu sliip er-li".into(),
                    id: "Saya masuk shift pagi kemarin, jadi saya tidur lebih awal.".into(),
                    context: "Simple Past memakai Verb 2 (worked, went)".into(),
                },
                ExampleSentence {
                    en: "Have you ever tried authentic Italian pizza?".into(),
                    phonetic: "hav yu e-ver traid o-then-tik i-ta-lyan pit-sa".into(),
                    id: "Apakah kamu pernah mencoba pizza Italia asli?".into(),
                    context: "Present Perfect untuk menanyakan pengalaman hidup".into(),
                },
                ExampleSentence {
                    en: "Look at those dark clouds! It is going to rain soon.".into(),
                    phonetic: "luk et dhouz dark klaudz! it is go-ing tu rein suun".into(),
                    id: "Lihat awan gelap itu! Sebentar lagi akan hujan.".into(),
                    context: "'Going to' dipakai karena sudah ada tanda nyata".into(),
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membahas Rencana Akhir Pekan".into(),
                lines: vec![
                    DialogueLine {
                        speaker: "Bima".into(),
                        en: "Have you finished your daily report yet?".into(),
                        id: "Apakah kamu sudah menyelesaikan laporan harianmu?".into(),
                    },
                    DialogueLine {
                        speaker: "Haikal".into(),
                        en: "Yes, I finished it ten minutes ago. Now I am packing my bag.".into(),
                        id: "Ya, saya menyelesaikannya sepuluh menit lalu. Sekarang saya sedang merapikan tas.".into(),
                    },
                    DialogueLine {
                        speaker: "Bima".into(),
                        en: "Awesome! What are you going to do after work?".into(),
                        id: "Mantap! Kamu mau ngapain setelah pulang kerja?".into(),
                    },
                    DialogueLine {
                        speaker: "Haikal".into(),
                        en: "I am going to grab a burger and relax at my boarding house.".into(),
                        id: "Saya mau beli burger dan santai di kosan.".into(),
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I have went to Jakarta last year.".into(),
                    right: "I went to Jakarta last year.".into(),
                    reason: "Jika ada keterangan waktu lampau yang spesifik ('last year'), wajib pakai Simple Past (Verb 2: went), bukan Present Perfect.".into(),
                },
                MistakeItem {
                    wrong: "She is study English every night.".into(),
                    right: "She studies English every night.".into(),
                    reason: "'Every night' adalah rutinitas, gunakan Simple Present (studies), bukan 'is study'.".into(),
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi kalimat: 'Don't make noise! The baby ___ right now.'",
                    options: vec!["sleeps".into(), "slept".into(), "is sleeping".into(), "will sleep".into()],
                    answer_index: 2,
                    explanation: "Penanda waktu 'right now' menunjukkan kejadian sedang berlangsung (Present Continuous: is sleeping).".into(),
                },
            ],
        },
        Chapter {
            id: 4,
            part: "Bagian II • Waktu & Struktur Kalimat".into(),
            number_label: "Bab 04".into(),
            title: "Irregular Verbs & Modal Verbs (Can, Should, Must, Would)".into(),
            subtitle: "Daftar kata kerja tak beraturan wajib hafal serta kata bantu sakti untuk meminta tolong, memberi saran, dan bersikap sopan.".into(),
            level: "Dasar - Menengah".into(),
            read_minutes: 9,
            core_analogy: "Modal Verbs (can, could, will, would, should, must) adalah 'bumbu rasa' pada kata kerja. Begitu kamu menaruh modal verb, kata kerja di belakangnya SELALU kembali ke bentuk dasar murni (Verb 1) tanpa -s, -ed, atau -ing.",
            sections: vec![
                SectionBlock {
                    heading: "1. Lima Modal Verbs Paling Berguna Setiap Hari".into(),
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
                            label: "Aturan Emas Modal Verbs".into(),
                            formula: "Subject + Modal (can/should/must/would) + Verb 1 Murni".into(),
                            note: "Contoh: She must go now. (Bukan 'must goes' atau 'must going').".into(),
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "20 Irregular Verbs (Kata Kerja Tak Beraturan) Paling Sering Dipakai".into(),
                    headers: vec!["Verb 1 (Sekarang)".into(), "Verb 2 (Lampau)".into(), "Verb 3 (Sudah)".into(), "Arti".into()],
                    rows: vec![
                        vec!["go".into(), "went".into(), "gone".into(), "pergi".into()],
                        vec!["eat".into(), "ate".into(), "eaten".into(), "makan".into()],
                        vec!["drink".into(), "drank".into(), "drunk".into(), "minum".into()],
                        vec!["buy".into(), "bought".into(), "bought".into(), "membeli".into()],
                        vec!["bring".into(), "brought".into(), "brought".into(), "membawa".into()],
                        vec!["take".into(), "took".into(), "taken".into(), "mengambil".into()],
                        vec!["give".into(), "gave".into(), "given".into(), "memberi".into()],
                        vec!["make".into(), "made".into(), "made".into(), "membuat".into()],
                        vec!["see".into(), "saw".into(), "seen".into(), "melihat".into()],
                        vec!["come".into(), "came".into(), "come".into(), "datang".into()],
                        vec!["know".into(), "knew".into(), "known".into(), "tahu / kenal".into()],
                        vec!["think".into(), "thought".into(), "thought".into(), "berpikir".into()],
                        vec!["write".into(), "wrote".into(), "written".into(), "menulis".into()],
                        vec!["read (riid)".into(), "read (red)".into(), "read (red)".into(), "membaca".into()],
                        vec!["pay".into(), "paid".into(), "paid".into(), "membayar".into()],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Could you repeat that a little more slowly, please?".into(),
                    phonetic: "kud yu ri-piit dhat e li-tel mor slou-li, pliiz".into(),
                    id: "Bisakah Anda mengulanginya sedikit lebih pelan?".into(),
                    context: "Kalimat penyelamat saat lawan bicara terlalu cepat".into(),
                },
                ExampleSentence {
                    en: "I bought two bottles of mineral water at the store.".into(),
                    phonetic: "ai bot tu bo-telz ov mi-ne-ral wo-ter et dhe stor".into(),
                    id: "Saya membeli dua botol air mineral di toko.".into(),
                    context: "Verb 2 dari 'buy' adalah 'bought'".into(),
                },
                ExampleSentence {
                    en: "You should back up your code before deploying it.".into(),
                    phonetic: "yu shud bek ap yor koud bi-for di-ploi-ing it".into(),
                    id: "Kamu sebaiknya mencadangkan kodemu sebelum men-deploy-nya.".into(),
                    context: "Memberi saran dengan 'should'".into(),
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Memesan Makanan dengan Sopan".into(),
                lines: vec![
                    DialogueLine {
                        speaker: "Cashier".into(),
                        en: "Good evening! What would you like to order today?".into(),
                        id: "Selamat malam! Anda ingin memesan apa hari ini?".into(),
                    },
                    DialogueLine {
                        speaker: "Haikal".into(),
                        en: "I would like one double cheese burger and an iced tea, please.".into(),
                        id: "Saya mau satu double cheese burger dan satu es teh, tolong.".into(),
                    },
                    DialogueLine {
                        speaker: "Cashier".into(),
                        en: "Sure! Would you like to pay by cash or QRIS?".into(),
                        id: "Baik! Anda ingin membayar pakai tunai atau QRIS?".into(),
                    },
                    DialogueLine {
                        speaker: "Haikal".into(),
                        en: "I will pay with QRIS. Can I get extra chili sauce?".into(),
                        id: "Saya bayar pakai QRIS. Boleh saya minta saus sambal ekstra?".into(),
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "He can swims very fast.".into(),
                    right: "He can swim very fast.".into(),
                    reason: "Setelah modal 'can', kata kerja tidak boleh ditambah -s.".into(),
                },
                MistakeItem {
                    wrong: "I buyed a new charger yesterday.".into(),
                    right: "I bought a new charger yesterday.".into(),
                    reason: "'Buy' adalah kata kerja tak beraturan; bentuk lampaunya 'bought', bukan 'buyed'.".into(),
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah cara paling sopan untuk memesan makanan di restoran?",
                    options: vec![
                        "Give me a burger.".into(),
                        "I want burger now.".into(),
                        "I would like a burger, please.".into(),
                        "I must eat a burger.".into(),
                    ],
                    answer_index: 2,
                    explanation: "'I would like ..., please' adalah standar sopan santun penutur asli saat memesan.".into(),
                },
            ],
        },
        Chapter {
            id: 5,
            part: "Bagian II • Waktu & Struktur Kalimat".into(),
            number_label: "Bab 05".into(),
            title: "Artikel (A, An, The) & Kata Benda Terhitung vs Tak Terhitung".into(),
            subtitle: "Kapan memakai 'a' vs 'an', kapan memakai 'the', serta perbedaan 'many' dan 'much' agar tidak salah hitung.".into(),
            level: "Menengah".into(),
            read_minutes: 8,
            core_analogy: "'A / An' artinya 'sebuah/seorang yang mana saja (belum spesifik)'. Begitu kedua pembicara sudah tahu benda mana yang dimaksud, benda itu naik pangkat memakai 'The'.",
            sections: vec![
                SectionBlock {
                    heading: "1. Rahasia 'A' vs 'An': Ikuti BUNYI, Bukan Huruf!".into(),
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
                    heading: "2. Countable (Bisa Dihitung) vs Uncountable (Tak Terhitung)".into(),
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
                    title: "Perbandingan Penentu Jumlah".into(),
                    headers: vec!["Kata".into(), "Untuk Benda".into(), "Contoh Benar".into(), "Contoh Salah".into()],
                    rows: vec![
                        vec!["Many".into(), "Bisa dihitung (jamak)".into(), "many burgers, many books".into(), "many water".into()],
                        vec!["Much".into(), "Tak terhitung".into(), "much sugar, how much time".into(), "much people".into()],
                        vec!["A few".into(), "Sedikit (bisa dihitung)".into(), "a few minutes".into(), "a few money".into()],
                        vec!["A little".into(), "Sedikit (tak terhitung)".into(), "a little salt".into(), "a little cars".into()],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I bought a burger and an iced lemon tea. The burger was huge!".into(),
                    phonetic: "ai bot e ber-ger end an aist le-mon ti. dhe ber-ger woz hyuuj".into(),
                    id: "Saya beli sebuah burger dan segelas es teh lemon. Burgernya gede banget!".into(),
                    context: "Awalnya pakai 'a burger', lalu kalimat kedua jadi 'The burger'".into(),
                },
                ExampleSentence {
                    en: "Can you give me a little more information about this promo?".into(),
                    phonetic: "ken yu giv mi e li-tel mor in-for-mei-shon e-baut dhis pro-mo".into(),
                    id: "Bisakah Anda memberi saya sedikit informasi tambahan tentang promo ini?".into(),
                    context: "'Information' tidak pernah memakai -s ('informations' itu salah)".into(),
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengecek Stok Barang di Toko".into(),
                lines: vec![
                    DialogueLine {
                        speaker: "Supervisor".into(),
                        en: "How much milk do we have left in the chiller?".into(),
                        id: "Berapa banyak susu yang tersisa di lemari pendingin?".into(),
                    },
                    DialogueLine {
                        speaker: "Haikal".into(),
                        en: "We only have a few cartons left, maybe five or six.".into(),
                        id: "Kita cuma punya beberapa karton tersisa, mungkin lima atau enam.".into(),
                    },
                    DialogueLine {
                        speaker: "Supervisor".into(),
                        en: "Okay, please restock a lot of bottles before the evening rush.".into(),
                        id: "Oke, tolong isi ulang banyak botol sebelum jam ramai sore nanti.".into(),
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I need many informations.".into(),
                    right: "I need a lot of information. / some information.".into(),
                    reason: "'Information' adalah uncountable noun (tidak bisa dijamakkan dengan -s).".into(),
                },
                MistakeItem {
                    wrong: "Wait for me a hour.".into(),
                    right: "Wait for me an hour.".into(),
                    reason: "Huruf 'h' pada 'hour' tidak dibaca (dibaca 'auer'), sehingga memakai 'an'.".into(),
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih frasa yang paling tepat:",
                    options: vec![
                        "an university".into(),
                        "a hour".into(),
                        "an honest person".into(),
                        "much apples".into(),
                    ],
                    answer_index: 2,
                    explanation: "'Honest' dibaca 'onest' (bunyi vokal 'o'), sehingga memakai artikel 'an'.".into(),
                },
            ],
        },
        Chapter {
            id: 6,
            part: "Bagian II • Waktu & Struktur Kalimat".into(),
            number_label: "Bab 06".into(),
            title: "Adjectives, Adverbs & Tingkat Perbandingan".into(),
            subtitle: "Cara mendeskripsikan benda dengan detail, membedakan kata sifat vs kata keterangan, dan membandingkan dua hal.".into(),
            level: "Menengah".into(),
            read_minutes: 8,
            core_analogy: "Di bahasa Indonesia kita menyebut bendanya dulu baru sifatnya ('burger besar'). Di bahasa Inggris, sifatnya selalu maju ke depan membungkus bendanya ('big burger').",
            sections: vec![
                SectionBlock {
                    heading: "1. Membandingkan Dua Hal (Comparative) & Paling (Superlative)".into(),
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
                            label: "Rumus Perbandingan".into(),
                            formula: "A + is + [Adjective-er / more Adjective] + than + B".into(),
                            note: "Contoh: Coding on a PC is faster than coding on a phone.".into(),
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Tabel Tingkat Perbandingan Kata Sifat".into(),
                    headers: vec!["Kata Dasar".into(), "Lebih ... (Comparative)".into(), "Paling ... (Superlative)".into(), "Arti".into()],
                    rows: vec![
                        vec!["big".into(), "bigger than".into(), "the biggest".into(), "besar".into()],
                        vec!["cheap".into(), "cheaper than".into(), "the cheapest".into(), "murah".into()],
                        vec!["easy".into(), "easier than".into(), "the easiest".into(), "mudah".into()],
                        vec!["expensive".into(), "more expensive than".into(), "the most expensive".into(), "mahal".into()],
                        vec!["good".into(), "better than".into(), "the best".into(), "bagus / baik".into()],
                        vec!["bad".into(), "worse than".into(), "the worst".into(), "buruk".into()],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "This beef burger is much better than the one we ate last week.".into(),
                    phonetic: "dhis biif ber-ger is mach be-ter dhan dhe wan wi eit last wiik".into(),
                    id: "Burger daging sapi ini jauh lebih enak daripada yang kita makan minggu lalu.".into(),
                    context: "Memakai 'better than' (bukan 'more good')".into(),
                },
                ExampleSentence {
                    en: "Rust runs super fast and uses very little memory.".into(),
                    phonetic: "rast ranz su-per fast end yu-zez ve-ri li-tel me-mo-ri".into(),
                    id: "Rust berjalan sangat cepat dan memakai sangat sedikit memori.".into(),
                    context: "'Fast' tetap 'fast' (tidak ada kata 'fastly')".into(),
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Memilih Paket Menu Promo".into(),
                lines: vec![
                    DialogueLine {
                        speaker: "Andi".into(),
                        en: "Which combo is better value, Combo A or Combo B?".into(),
                        id: "Paket mana yang lebih hemat, Paket A atau Paket B?".into(),
                    },
                    DialogueLine {
                        speaker: "Haikal".into(),
                        en: "Combo B is slightly more expensive, but the portion is much bigger.".into(),
                        id: "Paket B sedikit lebih mahal, tapi porsinya jauh lebih besar.".into(),
                    },
                    DialogueLine {
                        speaker: "Andi".into(),
                        en: "Let's get Combo B then. It sounds like the best deal!".into(),
                        id: "Kalau begitu kita ambil Paket B saja. Kedengarannya penawaran terbaik!".into(),
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "This phone is more cheaper than that one.".into(),
                    right: "This phone is cheaper than that one.".into(),
                    reason: "Jangan menggabungkan 'more' dengan akhiran '-er' sekaligus.".into(),
                },
                MistakeItem {
                    wrong: "He speaks English very good.".into(),
                    right: "He speaks English very well.".into(),
                    reason: "Untuk menjelaskan cara melakukan kata kerja ('speaks'), gunakan adverb 'well', bukan 'good'.".into(),
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Bentuk perbandingan yang tepat untuk 'good' adalah:",
                    options: vec!["gooder than".into(), "more good than".into(), "better than".into(), "the better".into()],
                    answer_index: 2,
                    explanation: "'Good' berubah secara tidak beraturan menjadi 'better than' (lebih baik dari).".into(),
                },
            ],
        },
        Chapter {
            id: 7,
            part: "Bagian II • Waktu & Struktur Kalimat".into(),
            number_label: "Bab 07".into(),
            title: "Trik Piramida Preposisi: IN, ON, AT".into(),
            subtitle: "Cara visual agar tidak pernah tertukar lagi saat menyebut jam, hari, tanggal, nama jalan, maupun kota.".into(),
            level: "Dasar - Menengah".into(),
            read_minutes: 7,
            core_analogy: "Bayangkan piramida terbalik: bagian atas paling LEBAR/UMUM pakai IN (bulan, tahun, kota, negara), bagian tengah lebih SPESIFIK pakai ON (hari, tanggal, nama jalan), dan ujung bawah paling TAJAM/PRESISI pakai AT (jam tepat, alamat lengkap bernomor).",
            sections: vec![
                SectionBlock {
                    heading: "1. Aturan Piramida Terbalik IN – ON – AT".into(),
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
                    title: "Ringkasan Piramida IN – ON – AT".into(),
                    headers: vec!["Preposisi".into(), "Untuk Waktu".into(), "Untuk Tempat".into()],
                    rows: vec![
                        vec!["IN (Umum)".into(), "in 2026, in October, in the evening".into(), "in Semarang, in Java, in a box".into()],
                        vec!["ON (Spesifik)".into(), "on Friday, on 17 August, on weekends".into(), "on Sudirman Street, on the 2nd floor".into()],
                        vec!["AT (Presisi)".into(), "at 06:30 AM, at midnight, at lunch time".into(), "at Alfamart, at home, at the airport".into()],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "My morning shift starts at 6:00 AM on Monday.".into(),
                    phonetic: "mai mor-ning shift starts et siks ei-em on man-dei".into(),
                    id: "Shift pagi saya mulai pukul 06.00 pagi pada hari Senin.".into(),
                    context: "Jam pakai 'at', hari pakai 'on'".into(),
                },
                ExampleSentence {
                    en: "I live in Semarang, right on Anjasmoro Raya Street.".into(),
                    phonetic: "ai liv in Se-ma-rang, rait on An-jas-mo-ro Ra-ya Striit".into(),
                    id: "Saya tinggal di Semarang, tepatnya di Jalan Anjasmoro Raya.".into(),
                    context: "Nama kota pakai 'in', nama jalan tanpa nomor pakai 'on'".into(),
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membuat Janji Ketemuan".into(),
                lines: vec![
                    DialogueLine {
                        speaker: "Rizal".into(),
                        en: "When shall we meet up tomorrow?".into(),
                        id: "Kapan kita ketemuan besok?".into(),
                    },
                    DialogueLine {
                        speaker: "Haikal".into(),
                        en: "Let's meet at 4:30 PM at the coffee shop on Pamularsih Street.".into(),
                        id: "Ayo ketemu jam 4.30 sore di kedai kopi di Jalan Pamularsih.".into(),
                    },
                    DialogueLine {
                        speaker: "Rizal".into(),
                        en: "Deal! See you in the afternoon.".into(),
                        id: "Sip! Sampai ketemu sore nanti.".into(),
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "See you in Monday at 8 PM.".into(),
                    right: "See you on Monday at 8 PM.".into(),
                    reason: "Semua nama hari (Monday–Sunday) wajib memakai 'on', bukan 'in'.".into(),
                },
                MistakeItem {
                    wrong: "I arrived at Semarang yesterday.".into(),
                    right: "I arrived in Semarang yesterday.".into(),
                    reason: "Untuk kota besar atau negara setelah 'arrive', gunakan 'in'.".into(),
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi: 'The meeting begins ___ 9:00 AM ___ Friday.'",
                    options: vec!["in / on".into(), "at / on".into(), "on / at".into(), "at / in".into()],
                    answer_index: 1,
                    explanation: "Jam tepat memakai 'at', sedangkan nama hari memakai 'on'.".into(),
                },
            ],
        },
        Chapter {
            id: 8,
            part: "Bagian II • Waktu & Struktur Kalimat".into(),
            number_label: "Bab 08".into(),
            title: "Merangkai Kalimat Panjang dengan Conjunctions & If".into(),
            subtitle: "Berhenti bicara dengan kalimat pendek yang terputus-putus. Sambung idemu secara alami seperti penutur asli.".into(),
            level: "Menengah".into(),
            read_minutes: 9,
            core_analogy: "Kata penghubung (conjunctions) adalah engsel pintu. Tanpa engsel, dua papan kalimat hanya berdiri terpisah; dengan engsel yang tepat, ceritamu terbuka mulus dari awal sampai akhir.",
            sections: vec![
                SectionBlock {
                    heading: "1. Kata Penghubung Harian Paling Penting".into(),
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
                            label: "Kalimat Pengandaian Nyata (If Conditional Type 1)".into(),
                            formula: "If + Simple Present, Subject + will + Verb 1".into(),
                            note: "Contoh: If you practice every day, you will speak fluently.".into(),
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kapan Memakai Although vs But vs Because".into(),
                    headers: vec!["Kata".into(), "Hubungan Logika".into(), "Contoh Kalimat".into()],
                    rows: vec![
                        vec!["Because".into(), "Sebab → Akibat".into(), "I saved money because I want to invest in stocks.".into()],
                        vec!["So".into(), "Sebab → Maka Akibat".into(), "I want to invest, so I save money every month.".into()],
                        vec!["Although".into(), "Pertentangan di depan".into(), "Although I am tired, I still study English for 15 minutes.".into()],
                        vec!["If".into(), "Syarat & Hasil".into(), "If I finish early, I will deploy the website tonight.".into()],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "If you keep learning step by step, English will feel much easier.".into(),
                    phonetic: "if yu kiip ler-ning step bai step, ing-glish wil fiil mach i-zi-er".into(),
                    id: "Jika kamu terus belajar selangkah demi selangkah, bahasa Inggris akan terasa jauh lebih mudah.".into(),
                    context: "Kalimat syarat & hasil yang realistis".into(),
                },
                ExampleSentence {
                    en: "Even though the shift was busy, everything went smoothly.".into(),
                    phonetic: "i-ven dhou dhe shift woz bi-zi, ev-ri-thing went smuuth-li".into(),
                    id: "Meskipun shift tadi sibuk, semuanya berjalan lancar.".into(),
                    context: "'Even though' memberi penekanan lebih kuat dari 'although'".into(),
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Diskusi Rencana Belajar & Proyek".into(),
                lines: vec![
                    DialogueLine {
                        speaker: "Fajar".into(),
                        en: "How do you manage to work full-time and still build apps?".into(),
                        id: "Gimana caramu tetap bisa kerja penuh waktu tapi masih bikin aplikasi?".into(),
                    },
                    DialogueLine {
                        speaker: "Haikal".into(),
                        en: "Although I only have one free hour at night, I use it consistently.".into(),
                        id: "Meskipun aku cuma punya satu jam luang di malam hari, aku memakainya secara konsisten.".into(),
                    },
                    DialogueLine {
                        speaker: "Fajar".into(),
                        en: "That makes sense. If I manage my time better, I can finish my project too.".into(),
                        id: "Masuk akal. Kalau aku mengatur waktuku lebih baik, aku juga bisa menyelesaikan proyekku.".into(),
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Although it is expensive, but I will buy it.".into(),
                    right: "Although it is expensive, I will buy it. / It is expensive, but I will buy it.".into(),
                    reason: "Pilih salah satu saja: pakai 'Although' di depan ATAU 'but' di tengah, jangan keduanya bersamaan.".into(),
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi kalimat: 'If it rains tonight, we ___ at home.'",
                    options: vec!["stayed".into(), "will stay".into(), "staying".into(), "are stay".into()],
                    answer_index: 1,
                    explanation: "Pola If Type 1: If + Simple Present ('rains'), diikuti hasil masa depan ('will stay').".into(),
                },
            ],
        },
        Chapter {
            id: 9,
            part: "Bagian III • Percakapan Nyata & Kefasihan".into(),
            number_label: "Bab 09".into(),
            title: "Percakapan Sehari-hari: Restoran, Belanja & Lingkungan Kerja".into(),
            subtitle: "Kumpulan kalimat siap pakai untuk transaksi nyata, melayani pelanggan asing, dan obrolan ringan.",
            level: "Menengah - Mahir".into(),
            read_minutes: 10,
            core_analogy: "Dalam percakapan nyata, kelancaran bukan berarti memakai kata-kata sastra yang rumit, melainkan memilih frasa pendek yang jelas, ramah, dan langsung ke inti maksud.",
            sections: vec![
                SectionBlock {
                    heading: "1. Situasi Ritel & Melayani Pelanggan (Store / Cashier)".into(),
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
                    heading: "2. Situasi Memesan Makanan di Restoran atau Kafe".into(),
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
                    title: "Kamus Mini Transaksi & Restoran".into(),
                    headers: vec!["Frasa Bahasa Inggris".into(), "Arti & Konteks".into()],
                    rows: vec![
                        vec!["For here or to go?".into(), "Makan di tempat atau dibungkus?".into()],
                        vec!["Out of stock".into(), "Stok barang habis".into()],
                        vec!["Keep the change".into(), "Ambil saja kembaliannya".into()],
                        vec!["Do you have a smaller bill?".into(), "Apakah ada uang pecahan lebih kecil?".into()],
                        vec!["It's on the house".into(), "Gratis dari restoran/toko".into()],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Excuse me, where can I find cold drinks and snacks?".into(),
                    phonetic: "eks-kyuuz mi, wer ken ai faind kould drinks end sneks".into(),
                    id: "Permisi, di sebelah mana saya bisa menemukan minuman dingin dan camilan?".into(),
                    context: "Menanyakan rak produk di toko".into(),
                },
                ExampleSentence {
                    en: "Sorry, that item is currently out of stock, but we have a similar brand.".into(),
                    phonetic: "so-ri, dhat ai-tem iz ka-rent-li aut ov stok, bat wi hav e si-mi-ler brend".into(),
                    id: "Maaf, barang itu sedang kosong stoknya, tapi kami punya merek serupa.".into(),
                    context: "Menawarkan alternatif saat stok habis".into(),
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Pelanggan Asing Bertanya Produk di Minimarket".into(),
                lines: vec![
                    DialogueLine {
                        speaker: "Tourist".into(),
                        en: "Excuse me, do you sell local SIM cards or top-up vouchers here?".into(),
                        id: "Permisi, apakah di sini menjual kartu SIM lokal atau voucher isi ulang?".into(),
                    },
                    DialogueLine {
                        speaker: "Staff".into(),
                        en: "Yes, we sell data top-up vouchers right here at the counter. Which provider do you use?".into(),
                        id: "Ya, kami menjual voucher isi ulang data di kasir ini. Anda pakai operator apa?".into(),
                    },
                    DialogueLine {
                        speaker: "Tourist".into(),
                        en: "Telkomsel, please. How much is the 10 gigabyte package?".into(),
                        id: "Telkomsel, tolong. Berapa harga paket 10 gigabyte?".into(),
                    },
                    DialogueLine {
                        speaker: "Staff".into(),
                        en: "It is forty-five thousand rupiah. Please type your phone number on this screen.".into(),
                        id: "Harganya empat puluh lima ribu rupiah. Silakan ketik nomor HP Anda di layar ini.".into(),
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Take away or eat here? (terlalu kaku)".into(),
                    right: "For here or to go?".into(),
                    reason: "'For here or to go?' adalah ungkapan paling standar dan natural di seluruh dunia.".into(),
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Jika kamu ingin makananmu dibungkus untuk dibawa pulang, kamu menjawab:",
                    options: vec!["For here, please.".into(), "To go, please.".into(), "Take out me.".into(), "Go food please.".into()],
                    answer_index: 1,
                    explanation: "'To go, please' berarti dibungkus untuk dibawa pergi.".into(),
                },
            ],
        },
        Chapter {
            id: 10,
            part: "Bagian III • Percakapan Nyata & Kefasihan".into(),
            number_label: "Bab 10".into(),
            title: "Phrasal Verbs & Idiom Populer Native Speaker".into(),
            subtitle: "Memahami gabungan kata kerja yang sering muncul di film, YouTube, dan obrolan santai tapi maknanya berbeda dari terjemahan kata per kata.",
            level: "Menengah - Mahir".into(),
            read_minutes: 9,
            core_analogy: "Phrasal verb itu seperti resep masakan: 'give' (memberi) + 'up' (ke atas) kalau dicampur tidak berarti 'memberi ke atas', melainkan 'menyerah'!",
            sections: vec![
                SectionBlock {
                    heading: "1. 10 Phrasal Verbs Wajib Tahu".into(),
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
                    title: "Idiom Harian & Artinya yang Sebenarnya".into(),
                    headers: vec!["Idiom".into(), "Arti Sebenarnya".into(), "Contoh Kalimat".into()],
                    rows: vec![
                        vec!["Piece of cake".into(), "Sangat mudah".into(), "That quiz was a piece of cake!".into()],
                        vec!["Break a leg".into(), "Semoga sukses!".into(), "You have an interview today? Break a leg!".into()],
                        vec!["Call it a day".into(), "Menyudahi pekerjaan hari ini".into(), "It's 10 PM, let's call it a day.".into()],
                        vec!["Under the weather".into(), "Sedang kurang enak badan".into(), "I feel a bit under the weather today.".into()],
                        vec!["Once in a blue moon".into(), "Sangat jarang terjadi".into(), "I only eat fast food once in a blue moon.".into()],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "It took me two hours, but I finally figured out how to deploy Rust on Vercel.".into(),
                    phonetic: "it tuk mi tu au-erz, bat ai fai-na-li fi-gerd aut hau tu di-ploi rast on ver-sel".into(),
                    id: "Butuh dua jam, tapi akhirnya saya berhasil memecahkan cara deploy Rust di Vercel.".into(),
                    context: "'Figure out' = berhasil memahami/memecahkan masalah".into(),
                },
                ExampleSentence {
                    en: "We have been coding for five hours—let's call it a day and get some food.".into(),
                    phonetic: "wi hav biin ko-ding for faiv au-erz—lets kol it e dei end get sam fuud".into(),
                    id: "Kita sudah ngoding lima jam—ayo udahan hari ini dan cari makan.".into(),
                    context: "'Call it a day' = menyudahi aktivitas hari ini".into(),
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Berhasil Memperbaiki Error Program".into(),
                lines: vec![
                    DialogueLine {
                        speaker: "Kevin".into(),
                        en: "Did you fix that server error yet, or are you going to give up?".into(),
                        id: "Sudah berhasil perbaiki error server tadi, atau kamu mau menyerah?".into(),
                    },
                    DialogueLine {
                        speaker: "Haikal".into(),
                        en: "No way! I just figured it out. It was just a missing comma in the JSON config.".into(),
                        id: "Nggak mungkin! Aku baru saja nemu solusinya. Ternyata cuma kurang tanda koma di konfigurasi JSON.".into(),
                    },
                    DialogueLine {
                        speaker: "Kevin".into(),
                        en: "Haha, classic! Now let's call it a day and hang out.".into(),
                        id: "Haha, klasik! Sekarang ayo kita udahan hari ini dan nongkrong.".into(),
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I look forward to meet you.".into(),
                    right: "I look forward to meeting you.".into(),
                    reason: "Setelah frasa 'look forward to', kata kerja wajib berbentuk Verb-ing.".into(),
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Jika temanmu berkata 'That exam was a piece of cake!', apa maksudnya?",
                    options: vec![
                        "Ujiannya tentang cara membuat kue.".into(),
                        "Ujiannya sangat mudah.".into(),
                        "Dia lapar saat ujian.".into(),
                        "Ujiannya sangat sulit.".into(),
                    ],
                    answer_index: 1,
                    explanation: "'A piece of cake' adalah idiom populer yang artinya sesuatu yang sangat mudah dilakukan.".into(),
                },
            ],
        },
        Chapter {
            id: 11,
            part: "Bagian III • Percakapan Nyata & Kefasihan".into(),
            number_label: "Bab 11".into(),
            title: "Reading Comprehension: Bacaan Cerita & Teknologi".into(),
            subtitle: "Melatih pemahaman membaca teks panjang melalui cerita inspiratif dan artikel ringan dengan konteks nyata.",
            level: "Menengah - Mahir".into(),
            read_minutes: 11,
            core_analogy: "Saat membaca teks bahasa Inggris panjang, jangan berhenti setiap kali bertemu satu kata asing. Tangkap dulu ide utama satu paragraf dari konteks kalimat di sekitarnya, baru cek kosakata kunci.",
            sections: vec![
                SectionBlock {
                    heading: "Bacaan 1 • Building Big Dreams from a Small Room".into(),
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
                    heading: "Terjemahan & Analisis Bacaan".into(),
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
                    title: "Kosakata Penting dari Bacaan".into(),
                    headers: vec!["Kata / Frasa".into(), "Jenis Kata".into(), "Arti".into()],
                    rows: vec![
                        vec!["return".into(), "Verb".into(), "kembali".into()],
                        vec!["instead of".into(), "Preposition".into(), "alih-alih / daripada".into()],
                        vec!["carefully".into(), "Adverb".into(), "dengan teliti / hati-hati".into()],
                        vec!["tiny".into(), "Adjective".into(), "sangat kecil".into()],
                        vec!["prove".into(), "Verb".into(), "membuktikan".into()],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Consistency matters far more than having expensive equipment.".into(),
                    phonetic: "kon-sis-ten-si ma-terz far mor dhan ha-ving eks-pen-siv i-kwip-ment".into(),
                    id: "Konsistensi jauh lebih penting daripada memiliki peralatan mahal.".into(),
                    context: "Kalimat inti dari bacaan".into(),
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Berdiskusi Tentang Isi Bacaan".into(),
                lines: vec![
                    DialogueLine {
                        speaker: "Tutor".into(),
                        en: "What is the main message of the story you just read?".into(),
                        id: "Apa pesan utama dari cerita yang baru saja kamu baca?".into(),
                    },
                    DialogueLine {
                        speaker: "Student".into(),
                        en: "It shows that if you practice consistently every day, you can build great projects even with simple tools.".into(),
                        id: "Cerita itu menunjukkan bahwa jika kamu berlatih konsisten tiap hari, kamu bisa membuat proyek hebat bahkan dengan alat sederhana.".into(),
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Instead of give up, he kept trying.".into(),
                    right: "Instead of giving up, he kept trying.".into(),
                    reason: "Setelah 'instead of', kata kerja harus menggunakan bentuk Verb-ing ('giving up').".into(),
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Berdasarkan bacaan di atas, apa yang membuat proyek-proyek tersebut berhasil terwujud?",
                    options: vec![
                        "Membeli komputer paling mahal.".into(),
                        "Konsistensi berlatih setiap hari meski dengan perangkat sederhana.".into(),
                        "Menghindari semua error sejak hari pertama.".into(),
                        "Berhenti bekerja sepenuhnya.".into(),
                    ],
                    answer_index: 1,
                    explanation: "Paragraf terakhir menegaskan bahwa konsistensi jauh lebih penting daripada peralatan mahal.".into(),
                },
            ],
        },
        Chapter {
            id: 12,
            part: "Bagian III • Percakapan Nyata & Kefasihan".into(),
            number_label: "Bab 12".into(),
            title: "Cheat Sheet Anti-Salah & Rutinitas Latihan Harian".into(),
            subtitle: "Kumpulan koreksi kebiasaan bahasa Inggris orang Indonesia (Indonesianisms) serta panduan 15 menit sehari agar lancar bicara.",
            level: "Semua Level".into(),
            read_minutes: 8,
            core_analogy: "Belajar bahasa itu seperti melatih otot di gym: 15 menit latihan aktif bersuara setiap hari jauh lebih efektif daripada membaca teori 3 jam tapi hanya seminggu sekali.",
            sections: vec![
                SectionBlock {
                    heading: "1. Rutinitas 15 Menit Sehari (Metode Shadowing & Monolog)".into(),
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
                    title: "10 Kebiasaan Salah Orang Indonesia vs Bentuk Native yang Benar".into(),
                    headers: vec!["❌ Sering Diucapkan".into(), "✅ Seharusnya".into(), "Catatan".into()],
                    rows: vec![
                        vec!["Thanks before.".into(), "Thanks in advance.".into(), "'Thanks before' tidak dikenal di bahasa Inggris.".into()],
                        vec!["I am boring.".into(), "I am bored.".into(), "'Boring' = membosankan; 'Bored' = merasa bosan.".into()],
                        vec!["What is your job? (terlalu kaku)".into(), "What do you do for a living?".into(), "Cara sopan menanyakan pekerjaan.".into()],
                        vec!["I ever go to Bali.".into(), "I have been to Bali.".into(), "Gunakan Present Perfect untuk pengalaman.".into()],
                        vec!["Wait a minute, I want to toilet.".into(), "Excuse me, I need to use the restroom.".into(), "Lebih sopan dan natural.".into()],
                        vec!["Please repeat again.".into(), "Could you say that again, please?".into(), "'Repeat' sudah berarti mengulang, tidak perlu 'again'.".into()],
                        vec!["My body is not delicious.".into(), "I am not feeling well.".into(), "Jangan terjemahkan 'tidak enak badan' kata per kata.".into()],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Thanks in advance for your help! I really appreciate it.".into(),
                    phonetic: "thenks in ed-vans for yor help! ai ri-li e-pri-shi-eit it".into(),
                    id: "Terima kasih sebelumnya atas bantuanmu! Saya sangat menghargainya.".into(),
                    context: "Pengganti 'Thanks before' yang benar".into(),
                },
                ExampleSentence {
                    en: "I am a bit bored, so I am going to practice speaking English.".into(),
                    phonetic: "ai em e bit bord, so ai em go-ing tu prak-tis spi-king ing-glish".into(),
                    id: "Saya agak bosan, jadi saya mau latihan berbicara bahasa Inggris.".into(),
                    context: "Memakai 'bored' (merasa bosan), bukan 'boring'".into(),
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Penutup Buku — Siap Mempraktikkan Setiap Hari".into(),
                lines: vec![
                    DialogueLine {
                        speaker: "Mentor".into(),
                        en: "Congratulations on finishing all twelve chapters of this book!".into(),
                        id: "Selamat telah menyelesaikan seluruh dua belas bab buku ini!".into(),
                    },
                    DialogueLine {
                        speaker: "Haikal".into(),
                        en: "Thank you! Everything feels much clearer now. I will practice speaking every day.".into(),
                        id: "Terima kasih! Semuanya terasa jauh lebih jelas sekarang. Saya akan latihan bicara setiap hari.".into(),
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "This movie is very bored.".into(),
                    right: "This movie is very boring.".into(),
                    reason: "Filmnya yang membuat bosan (sifat benda → -ing), sedangkan penontonnya yang merasa bosan (perasaan orang → -ed).".into(),
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Bagaimana cara yang tepat mengatakan 'Terima kasih sebelumnya' dalam email atau chat?",
                    options: vec!["Thanks before.".into(), "Thank you first.".into(), "Thanks in advance.".into(), "Before thank you.".into()],
                    answer_index: 2,
                    explanation: "'Thanks in advance' adalah ungkapan baku dan sopan yang digunakan secara internasional.".into(),
                },
            ],
        },
    ]
}
