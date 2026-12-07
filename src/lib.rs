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
            "edition": "Edisi Komprehensif • Human-Natural Curriculum",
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
            part: "Bagian I • Fondasi Tata Bahasa & Pola Pikir",
            number_label: "Bab 01",
            title: "Cara Kerja Kalimat, Pronouns & Rahasia To Be",
            subtitle: "Memahami mengapa otak penutur asli selalu mencari kata kerja, menguasai kata ganti secara alami, dan memakai singkatan (contractions) agar tidak terdengar seperti robot.",
            level: "Dasar",
            read_minutes: 11,
            core_analogy: "Bayangkan setiap kalimat bahasa Inggris seperti rangkaian kereta api: gerbong depan (Subject) wajib ditarik oleh LOKOMOTIF (Kata Kerja / Verb). Kalau di pikiranmu tidak ada aktivitas fisik seperti makan, lari, atau membeli—misalnya cuma mau bilang 'Saya capek' atau 'Burgernya enak'—kamu wajib memasang lokomotif cadangan bernama TO BE (am, is, are) supaya keretanya sah jalan.",
            sections: vec![
                SectionBlock {
                    heading: "1. Dua Jalur Besar Kalimat: Aksi vs Kondisi",
                    paragraphs: vec![
                        "Pernahkah kamu merasa aneh kenapa 'Saya lapar' harus diterjemahkan menjadi 'I am hungry', padahal 'am' sendiri tidak punya arti yang jelas di kamus? Jawabannya terletak pada cara otak penutur bahasa Inggris menyusun realitas. Bagi mereka, setiap pernyataan tentang dunia harus punya jangkar waktu dan keberadaan.",
                        "Di bahasa Indonesia, kita bebas menempelkan subjek langsung dengan kata sifat atau tempat: 'Dia di kasir', 'Kopi ini pahit', 'Kami siap'. Di bahasa Inggris, kalimat tanpa kata kerja terasa menggantung seperti lagu yang berhenti sebelum nada terakhir. Karena itu, pisahkan semua kalimat di kepalamu ke dalam dua jalur tegas berikut:",
                    ],
                    bullets: vec![
                        "Jalur Verbal (Ada Gerakan/Aksi): Subjek langsung ketemu Kata Kerja (eat, drink, work, build, buy). Contoh: 'I drink black coffee' — jangan pernah selipkan 'am' di tengahnya!",
                        "Jalur Nominal (Sifat, Profesi, Lokasi, Perasaan): Tidak ada aksi fisik, maka wajib pasang am / is / are sebagai jembatan. Contoh: 'The coffee is bitter', 'We are at the counter'.",
                        "Aturan Pasangan Emas: 'I' hanya berjodoh dengan 'am'. Subjek tunggal (He, She, It, my friend, the burger) memakai 'is'. Subjek jamak atau kamu (You, We, They) memakai 'are'.",
                        " Jebakan Klasik Pemula: Menggabungkan To Be dengan Verb-1. Kalimat 'I am agree' atau 'She is work here' terdengar sangat janggal di telinga native speaker. Cukup katakan 'I agree' atau 'She works here'.",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Jalur 1 • Kalimat Aksi (Verbal)",
                            formula: "Subject + Verb 1 (tambah -s/-es khusus He/She/It) + Object",
                            note: "Contoh: I check the inventory. / She checks the inventory every morning.",
                        },
                        FormulaBox {
                            label: "Jalur 2 • Kalimat Kondisi/Sifat/Lokasi (Nominal)",
                            formula: "Subject + am / is / are + Kata Sifat / Profesi / Tempat",
                            note: "Contoh: The store is super busy tonight. / They are exhausted after the shift.",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Subject, Object, Kepemilikan & Reflexive Pronouns",
                    paragraphs: vec![
                        "Dalam obrolan cepat, penutur asli sangat peka terhadap posisi kata ganti. Kata 'I' dan 'me' sama-sama berarti 'saya', tetapi tugasnya bertolak belakang. 'I' adalah sang pelaku yang memulai aksi di depan, sedangkan 'me' adalah pihak yang menerima dampak di belakang.",
                        "Selain itu, ada satu bentuk yang sering luput dipelajari pemula tapi dipakai setiap hari dalam obrolan santai: Reflexive Pronouns (myself, yourself, himself, themselves). Kata ini dipakai saat pelaku dan korbannya adalah orang yang sama, atau untuk menekankan bahwa kamu melakukannya sendiri tanpa bantuan orang lain.",
                    ],
                    bullets: vec![
                        "Subject (Pelaku di depan): I, You, We, They, He, She, It → 'She called me last night.'",
                        "Object (Sasaran di belakang kata kerja atau preposisi seperti to, for, with): me, you, us, them, him, her, it → 'Come with us!' (bukan 'with we').",
                        "Possessive Adjective (Menempel dengan kata benda): my, your, our, their, his, her, its → 'Where is my charger?'",
                        "Possessive Pronoun (Berdiri sendiri tanpa mengulang benda): mine, yours, ours, theirs, his, hers → 'That seat is mine.' (Kursi itu milikku.)",
                        "Reflexive (Sendiri / Diri sendiri): 'I taught myself how to code.' (Saya belajar ngoding secara otodidak.)",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Pola Kepemilikan Tanpa Pengulangan",
                            formula: "Possessive Adjective + Noun  ↔  Possessive Pronoun (tanpa Noun)",
                            note: "Contoh: 'This is my phone' → 'This phone is mine.'",
                        },
                    ],
                },
                SectionBlock {
                    heading: "3. Rahasia Terdengar Manusiawi: Contractions (Singkatan Alami)",
                    paragraphs: vec![
                        "Coba ucapkan 'I am going to the store, I do not know if it is open' dengan penuh. Terdengar sangat kaku, seperti pembaca berita tahun 1950-an atau dialog buku teks sekolah. Dalam percakapan manusia nyata—baik saat nongkrong, mengirim chat WhatsApp, maupun mengobrol dengan rekan kerja—penutur asli hampir selalu meleburkan kata ganti dan kata bantu.",
                        "Menggunakan singkatan (contractions) bukan berarti tidak sopan; justru itu tanda bahwa bahasa Inggrismu hidup dan mengalir alami. Bentuk penuh tanpa singkatan biasanya hanya dipakai saat kamu sedang marah, memberi penekanan tegas ('I AM ready!'), atau menulis dokumen hukum resmi.",
                    ],
                    bullets: vec![
                        "I am → I'm (baca: aim) | You are → You're (baca: yor) | We are → We're (baca: wir).",
                        "He is → He's (baca: hiiz) | She is → She's (baca: shiiz) | It is → It's (baca: its).",
                        "Is not → Isn't | Are not → Aren't | Do not → Don't | Does not → Doesn't.",
                        "Hati-hati membedakan 'It's' (singkatan dari It is / It has) dengan 'Its' tanpa apostrof (kepemilikan benda, misalnya: 'The cat licked its paw').",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Peta Lengkap Kata Ganti Manusia (Pronouns Matrix)",
                    headers: vec!["Subject (Pelaku)", "Object (Sasaran)", "Milik (+ Benda)", "Milik (Mandiri)", "Reflexive (Sendiri)"],
                    rows: vec![
                        vec!["I", "me", "my ...", "mine", "myself"],
                        vec!["You", "you", "your ...", "yours", "yourself / yourselves"],
                        vec!["We", "us", "our ...", "ours", "ourselves"],
                        vec!["They", "them", "their ...", "theirs", "themselves"],
                        vec!["He", "him", "his ...", "his", "himself"],
                        vec!["She", "her", "her ...", "hers", "herself"],
                        vec!["It", "it", "its ...", "—", "itself"],
                    ],
                },
                TableBlock {
                    title: "Perbandingan Kaku (Buku Teks) vs Alami (Manusia Nyata)",
                    headers: vec!["Versi Buku Teks (Kaku)", "Versi Percakapan Manusia", "Nuansa & Konteks"],
                    rows: vec![
                        vec!["I am very tired today.", "I'm exhausted today.", "Lebih ekspresif & natural."],
                        vec!["It is not a big problem.", "It's no big deal. / No worries.", "Santai dan menenangkan lawan bicara."],
                        vec!["She is my colleague.", "She's a coworker of mine.", "Sangat lazim dalam obrolan kerja."],
                        vec!["They are not here yet.", "They aren't here yet.", "Ritme bicara lebih cepat & mulus."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Honestly, I'm craving a huge double burger with melted mozzarella right now.",
                    phonetic: "o-nest-li, aim krei-ving e hyuuj da-bel ber-ger with mel-ted mot-sa-re-la rait nau",
                    id: "Jujur, aku lagi ngidam banget burger ganda ukuran besar pakai keju mozzarella lumer sekarang.",
                    context: "Memakai 'Honestly' dan kontraksi 'I'm' untuk ekspresi keinginan spontan yang manusiawi",
                },
                ExampleSentence {
                    en: "The restaurant down the street is packed every Friday night.",
                    phonetic: "dhe res-to-rant daun dhe striit iz pakt ev-ri frai-dei nait",
                    id: "Restoran di ujung jalan itu selalu penuh sesak setiap Jumat malam.",
                    context: "'Packed' jauh lebih natural dipakai manusia dibanding 'very crowded'",
                },
                ExampleSentence {
                    en: "Could you forward the promo recap to me before the shift ends?",
                    phonetic: "kud yu for-werd dhe pro-mo ri-kep tu mi bi-for dhe shift endz",
                    id: "Bisa tolong teruskan rekap promonya ke saya sebelum shift berakhir?",
                    context: "Memakai object pronoun 'me' setelah preposisi 'to' di lingkungan kerja",
                },
                ExampleSentence {
                    en: "He built the entire web app by himself on his Android phone.",
                    phonetic: "hi bilt dhi en-tai-er web ep bai him-self on hiz en-droid foun",
                    id: "Dia membangun seluruh aplikasi web itu sendirian lewat ponsel Android-nya.",
                    context: "Memakai 'by himself' untuk menekankan kemandirian",
                },
                ExampleSentence {
                    en: "Don't worry about the receipt—this meal is on me!",
                    phonetic: "dount wa-ri e-baut dhe ri-siit—dhis miil iz on mi",
                    id: "Nggak usah pusing soal struknya—makan kali ini aku yang traktir!",
                    context: "Ungkapan populer native: 'It's on me' = saya yang bayar/traktir",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Obrolan Santai Sepulang Shift di Kedai Burger",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "Hey! Are you waiting for a ride, or are you grabbing dinner first?",
                        id: "Hei! Kamu lagi nunggu jemputan, atau mau makan malam dulu?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I'm starving, man. My shift was nonstop today, so I'm treating myself to a big burger.",
                        id: "Aku kelaparan banget, bro. Shift-ku nggak berhenti-berhenti hari ini, jadi aku mau manjain diri pakai burger besar.",
                    },
                    DialogueLine {
                        speaker: "Raka",
                        en: "Sounds like a solid plan. Is the mozzarella burger here actually good?",
                        id: "Kedengarannya rencana mantap. Burger mozzarella di sini beneran enak?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Oh, it's amazing! The patty is super juicy, and they don't hold back on the cheese.",
                        id: "Oh, enak parah! Dagingnya juicy banget, dan mereka nggak pelit ngasih kejunya.",
                    },
                    DialogueLine {
                        speaker: "Raka",
                        en: "Alright, you convinced me. I'll order the exact same thing—and drinks are on me!",
                        id: "Oke, kamu berhasil ngeracunin aku. Aku pesan menu yang sama persis—dan minumannya aku yang traktir!",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Seriously? Awesome, thanks! Let's grab that corner table over there.",
                        id: "Seriusan? Mantap, makasih banyak! Ayo kita ambil meja pojok di sebelah sana.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I am agree with your opinion.",
                    right: "I agree with your opinion. / I totally agree with you.",
                    reason: "'Agree' adalah kata kerja (Verb). Memasang 'am' di depannya adalah kesalahan paling sering terjadi karena terpengaruh terjemahan 'Saya setuju'.",
                },
                MistakeItem {
                    wrong: "She very tired because she work all day.",
                    right: "She's very tired because she worked all day.",
                    reason: "'Tired' adalah kata sifat (wajib pakai 'is' / 's), dan kejadian sudah berlalu sehingga memakai 'worked'.",
                },
                MistakeItem {
                    wrong: "Between you and I, this task is hard.",
                    right: "Between you and me, this task is tough.",
                    reason: "Setelah preposisi 'between', kata ganti berada di posisi Object, sehingga wajib memakai 'me', bukan 'I'.",
                },
                MistakeItem {
                    wrong: "The dog wagged it's tail.",
                    right: "The dog wagged its tail.",
                    reason: "'Its' tanpa apostrof adalah kepemilikan untuk hewan/benda. 'It's' dengan apostrof artinya 'It is'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah kalimat yang paling alami dan benar secara tata bahasa saat berbicara dengan teman?",
                    options: vec![
                        "They is really excited about the trip.",
                        "They're really excited about the trip.",
                        "They excited about the trip.",
                        "They are excite about the trip.",
                    ],
                    answer_index: 1,
                    explanation: "Subjek 'They' berpasangan dengan 'are' (disingkat 'They're') untuk mendeskripsikan kata sifat 'excited'.",
                },
                QuizItem {
                    question: "Lengkapi kalimat: 'My coworker shared the spreadsheet link with ___.'",
                    options: vec!["I", "my", "me", "mine"],
                    answer_index: 2,
                    explanation: "Setelah preposisi 'with', posisi kata ganti adalah Object, yaitu 'me'.",
                },
                QuizItem {
                    question: "Apa arti ungkapan 'Don't worry, dinner is on me' dalam percakapan sehari-hari?",
                    options: vec![
                        "Makan malamnya tumpah ke baju saya.",
                        "Makan malam kali ini saya yang bayar/traktir.",
                        "Saya sedang memasak makan malam sendirian.",
                        "Giliran kamu yang membayar makan malam.",
                    ],
                    answer_index: 1,
                    explanation: "'It's on me' adalah idiom percakapan harian yang berarti 'saya yang mentraktir/membayar'.",
                },
            ],
        },
        Chapter {
            id: 2,
            part: "Bagian I • Fondasi Tata Bahasa & Pola Pikir",
            number_label: "Bab 02",
            title: "Seni Bertanya (5W + 1H), Why vs Because & Alasan Natural",
            subtitle: "Menguasai struktur pertanyaan tanpa gugup, membedakan Why, Because, Because of, dan How come, serta cara menjelaskan sebab-akibat seperti penutur asli.",
            level: "Dasar",
            read_minutes: 11,
            core_analogy: "Dalam bahasa Indonesia, mengubah kalimat berita menjadi pertanyaan cuma butuh menaikkan nada suara di ujung atau menempelkan kata 'apa/kenapa' di depan. Di bahasa Inggris, kalimat tanya punya mekanisme mekanis: kata bantu (do, does, did, am, is, are, can) harus melompat ke depan Subjek seperti lampu sein sebelum mobil berbelok.",
            sections: vec![
                SectionBlock {
                    heading: "1. Mengapa 'Why' & 'Because' Sering Bikin Lidah Kaku?",
                    paragraphs: vec![
                        "Saat belajar berbicara, dua kata paling sering muncul di kepala kita adalah 'Kenapa?' (Why) dan 'Karena...' (Because). Masalahnya, banyak pembelajar menerjemahkan struktur bahasa Indonesia mentah-mentah: 'Why you didn't come?' atau 'I late because traffic jam.'",
                        "Untuk terdengar seperti manusia yang fasih, ingat dua jembatan logika ini: 'Because' adalah jembatan yang butuh kalimat utuh (ada pelaku + kata kerja), sedangkan 'Because of' adalah jembatan singkat yang langsung menabrak kata benda atau situasi.",
                    ],
                    bullets: vec![
                        "Why + kata bantu + subjek + verb? → 'Why did you stay up so late?' (Kenapa kamu begadang sampai larut banget?)",
                        "Because + Subjek + Verb → 'Because I was fixing a bug in my Rust server.' (Karena aku lagi benerin bug di server Rust-ku.)",
                        "Because of + Kata Benda / Frasa Benda → 'The road was jammed because of the heavy rain.' (Jalannya macet karena hujan deras.)",
                        "Alternatif Kasual 'How come...?': Dalam obrolan santai antar teman, orang sering memakai 'How come' (Kok bisa / Kenapa sih) yang uniknya TIDAK perlu membalik kata bantu! Contoh: 'How come you're still awake?' (Kok kamu masih melek?).",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Pola Tanya Standar (Verbal)",
                            formula: "5W1H + do / does / did + Subject + Verb 1 Murni ?",
                            note: "Contoh: Where do you usually buy lunch? / Why does this app crash?",
                        },
                        FormulaBox {
                            label: "Pola Tanya Santai (How Come)",
                            formula: "How come + Subject + Verb / To Be (urutan kalimat biasa) ?",
                            note: "Contoh: How come you didn't tell me earlier? (Kok kamu nggak bilang dari tadi?)",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Menggali Cerita dengan 5W + 1H dan Variasi 'How'",
                    paragraphs: vec![
                        "Percakapan manusia tidak pernah satu arah. Jika kamu hanya menjawab 'Yes' atau 'No', obrolan langsung mati. Kata tanya 5W + 1H adalah alat pemancing cerita terbaik.",
                        "Khusus kata 'How', jangan hanya mengartikannya sebagai 'bagaimana'. Saat digandengkan dengan kata sifat atau keterangan lain, 'How' berubah menjadi alat ukur presisi untuk waktu, harga, jarak, hingga frekuensi.",
                    ],
                    bullets: vec![
                        "What (Apa / Yang mana) → 'What kind of music are you into?' (Kamu suka jenis musik apa?)",
                        "Where (Di mana / Ke mana) → 'Where did you get that jacket?' (Beli jaket itu di mana?)",
                        "When (Kapan) → 'When does your next shift start?' (Kapan shift berikutnya mulai?)",
                        "Who (Siapa) → 'Who told you about this place?' (Siapa yang ngasih tahu kamu soal tempat ini?)",
                        "How much / How many (Berapa harga / jumlah) → 'How much is the total?' / 'How many chapters are left?'",
                        "How long / How often (Berapa lama / Seberapa sering) → 'How long does it take to get there?' / 'How often do you practice?'",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "3. Menjawab 'Why' Secara Natural di Obrolan Harian",
                    paragraphs: vec![
                        "Di kelas bahasa Inggris formal, guru sering memaksa murid menjawab lengkap: 'Why are you late? I am late because I missed the bus.' Padahal dalam kehidupan nyata, mengulang pertanyaan sebelum 'because' terdengar sangat robotik!",
                        "Penutur asli hampir selalu memulai jawaban langsung dengan 'Because...', 'Well, the thing is...', atau 'Mostly because...'. Itu terdengar jauh lebih santai, jujur, dan mengalir.",
                    ],
                    bullets: vec![
                        "Langsung & Santai: 'Because my alarm didn't go off!' (Soalnya alarmku nggak bunyi!)",
                        "Memberi konteks dulu: 'Well, the thing is, the traffic was crazy tonight.' (Jadi gini, macetnya parah banget malam ini.)",
                        "Menyatakan akibat balik dengan 'That's why': 'My phone died—that's why I didn't reply.' (HP-ku mati—makanya aku nggak balas.)",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Spektrum Cara Bertanya & Menjelaskan Alasan",
                    headers: vec!["Ungkapan", "Tingkat Formalitas", "Pola Kalimat", "Contoh Nyata"],
                    rows: vec![
                        vec!["Why + aux + S + V?", "Netral / Standar", "Membalik kata bantu", "Why did you choose Rust for this project?"],
                        vec!["How come + S + V?", "Kasual / Akrab", "Tidak membalik kata bantu", "How come you know so much about coding?"],
                        vec!["Because + S + V", "Semua situasi", "Diikuti kalimat lengkap", "I learn English because I want better opportunities."],
                        vec!["Because of + Noun", "Semua situasi", "Diikuti kata/frasa benda", "We closed early because of a system update."],
                        vec!["That's why + S + V", "Percakapan natural", "Menjelaskan dampak", "I'm saving up—that's why I cook at home."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Why do you prefer coding on your phone instead of waiting for a laptop?",
                    phonetic: "wai du yu pri-fer ko-ding on yor foun in-sted ov wei-ting for e lep-top",
                    id: "Kenapa kamu lebih milih ngoding di HP daripada nunggu punya laptop?",
                    context: "Pertanyaan terbuka yang memancing penjelasan pribadi",
                },
                ExampleSentence {
                    en: "Mostly because I can build things anywhere, even during my 15-minute break.",
                    phonetic: "moust-li bi-koz ai ken bild thingz e-ni-wer, i-ven dyu-ring mai fif-tiin mi-nit breik",
                    id: "Utamanya karena aku bisa bikin sesuatu di mana aja, bahkan pas istirahat 15 menit.",
                    context: "Jawaban manusiawi memakai 'Mostly because...' tanpa mengulang pertanyaan",
                },
                ExampleSentence {
                    en: "How come the store is so quiet tonight? Is there a big event downtown?",
                    phonetic: "hau kam dhe stor iz so kwai-et tu-nait? iz dher e big i-vent daun-taun",
                    id: "Kok toko sepi banget malam ini ya? Ada acara besar di pusat kota?",
                    context: "Memakai 'How come' untuk rasa penasaran santai",
                },
                ExampleSentence {
                    en: "We couldn't deploy the update on time because of a slow internet connection.",
                    phonetic: "wi ku-dent di-ploi dhi ap-deit on taim bi-koz ov e slou in-ter-net ko-nek-shon",
                    id: "Kami nggak bisa men-deploy pembaruan tepat waktu karena koneksi internet yang lambat.",
                    context: "Memakai 'because of' diikuti frasa benda 'a slow internet connection'",
                },
                ExampleSentence {
                    en: "I forgot to charge my power bank—that's why my phone is at 5 percent.",
                    phonetic: "ai for-got tu charj mai pau-er benk—dhats wai mai foun iz et faiv per-sent",
                    id: "Aku lupa ngecas power bank—makanya baterai HP-ku tinggal 5 persen.",
                    context: "Menghubungkan sebab dan akibat dengan 'that's why'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengobrol di Ruang Istirahat Tentang Kebiasaan Belajar",
                lines: vec![
                    DialogueLine {
                        speaker: "Dina",
                        en: "Hey, you look super focused! What are you reading on your phone?",
                        id: "Hei, kamu kelihatan fokus banget! Lagi baca apa di HP?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Oh, I'm reading an interactive English book I built myself. Just reviewing a few chapters.",
                        id: "Oh, aku lagi baca buku bahasa Inggris interaktif yang aku bikin sendiri. Lagi ngulang beberapa bab aja.",
                    },
                    DialogueLine {
                        speaker: "Dina",
                        en: "Wait, you built it yourself? How come you never mentioned that before?",
                        id: "Tunggu, kamu bikin sendiri? Kok kamu nggak pernah cerita sebelumnya?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Haha, mainly because I wanted to finish the backend first before showing anyone.",
                        id: "Haha, utamanya sih karena aku pengen ngeberesin backend-nya dulu sebelum nunjukin ke orang-orang.",
                    },
                    DialogueLine {
                        speaker: "Dina",
                        en: "That's awesome! How long did it take you to put all of this together?",
                        id: "Keren banget! Butuh berapa lama buat nyusun semua ini?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "About a week of late-night coding. Whenever I get stuck, I just test small parts until it works.",
                        id: "Sekitar seminggu ngoding tengah malam. Tiap kali mentok, aku tes bagian kecilnya aja sampai jalan.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Why you didn't reply my message?",
                    right: "Why didn't you reply to my message?",
                    reason: "Dalam pertanyaan formal/standar, 'didn't' maju ke depan 'you', dan kata 'reply' membutuhkan preposisi 'to' sebelum objek.",
                },
                MistakeItem {
                    wrong: "I came late because traffic jam.",
                    right: "I arrived late because of the traffic jam. / because traffic was terrible.",
                    reason: "'Traffic jam' adalah kata benda tanpa kata kerja, jadi wajib memakai 'because of'.",
                },
                MistakeItem {
                    wrong: "How long you live in Semarang?",
                    right: "How long have you lived in Semarang?",
                    reason: "Menanyakan durasi dari masa lalu sampai sekarang menggunakan Present Perfect ('have you lived').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih kalimat yang benar saat menggunakan 'because of':",
                    options: vec![
                        "We stayed inside because of it was raining.",
                        "We stayed inside because of the heavy rain.",
                        "We stayed inside because the heavy rain.",
                        "We stayed inside because of raining hard.",
                    ],
                    answer_index: 1,
                    explanation: "'Because of' diikuti langsung oleh frasa kata benda ('the heavy rain'), bukan kalimat lengkap.",
                },
                QuizItem {
                    question: "Manakah versi kasual yang benar untuk menanyakan 'Kok kamu pulang lebih awal?'",
                    options: vec![
                        "How come are you going home early?",
                        "How come you're going home early?",
                        "Why you going home early?",
                        "How come do you go home early?",
                    ],
                    answer_index: 1,
                    explanation: "Setelah 'How come', susunan kalimat tetap seperti kalimat berita biasa ('you're going'), tidak dibalik.",
                },
            ],
        },
        Chapter {
            id: 3,
            part: "Bagian I • Fondasi Tata Bahasa & Pola Pikir",
            number_label: "Bab 03",
            title: "5 Tenses Inti untuk 90% Percakapan Nyata",
            subtitle: "Berhenti tersesat di hutan 16 rumus. Kuasai 5 mesin waktu percakapan manusia ini lengkap dengan nuansa perasaan di balik setiap pilihan waktu.",
            level: "Dasar - Menengah",
            read_minutes: 13,
            core_analogy: "Di bahasa Indonesia, kata 'makan' kebal terhadap waktu—kita cukup menempelkan kata 'tadi', 'lagi', 'sudah', atau 'besok'. Di bahasa Inggris, KATA KERJANYA sendirilah yang berganti seragam sesuai kapan kejadian itu berlangsung dan apakah kejadian itu sudah tuntas atau masih menggantung.",
            sections: vec![
                SectionBlock {
                    heading: "1. Lima Mesin Waktu Utama dalam Obrolan Sehari-hari",
                    paragraphs: vec![
                        "Banyak orang menyerah belajar bahasa Inggris karena disuruh menghafal 16 tenses sekaligus sebelum bisa memesan kopi. Faktanya, dalam ribuan jam percakapan nyata, film, dan podcast, sekitar 90% kalimat hanya berputar di lima pola waktu inti.",
                        "Kunci memahaminya bukan menghafal nama istilah Latinnya, melainkan merasakan 'suasana waktu' dari masing-masing pola:",
                    ],
                    bullets: vec![
                        "Simple Present (Fakta, Kebiasaan, Jadwal Rutin): 'I work the morning shift.' — Ini bukan tentang apa yang terjadi detik ini, tapi rutinitas hidupmu.",
                        "Present Continuous (Sedang Berlangsung Sekarang / Situasi Sementara): 'I'm updating the promo price list right now.' — Kejadiannya sedang bergerak di depan matamu.",
                        "Simple Past (Cerita Masa Lalu yang Sudah Tutup Buku): 'I bought two burgers last night.' — Waktunya jelas sudah lewat dan selesai.",
                        "Present Perfect (Jembatan Masa Lalu ke Sekarang): 'I have already finished my report.' — Fokusnya bukan kapan terjadinya, tapi statusnya sekarang SUDAH BERES.",
                        "Simple Future (Rencana & Keputusan Masa Depan): 'I'll send you the file tonight.' / 'I'm going to visit my family next month.'",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Sedang Terjadi (Present Continuous)",
                            formula: "Subject + am / is / are + Verb-ing",
                            note: "Contoh: Hold on, I'm checking the barcode scanner right now.",
                        },
                        FormulaBox {
                            label: "Sudah Selesai / Pengalaman (Present Perfect)",
                            formula: "Subject + have / has + Verb 3",
                            note: "Contoh: Have you ever tried deploying Rust on Android?",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Jebakan 'State Verbs': Kata Kerja yang Pantang Pakai -ing",
                    paragraphs: vec![
                        "Meskipun kamu sedang merasakannya detik ini juga, ada kelompok kata kerja yang berkaitan dengan pikiran, perasaan, dan kepemilikan (disebut State Verbs) yang hampir tidak pernah memakai bentuk '-ing'.",
                        "Misalnya, saat kamu baru paham penjelasan temanmu sekarang, jangan bilang 'I am understanding now', tapi katakan 'I understand now' atau 'Oh, I get it now!'.",
                    ],
                    bullets: vec![
                        "Pikiran: know (tahu), understand (paham), remember (ingat), believe (percaya), realize (menyadari).",
                        "Perasaan & Keinginan: want (ingin), need (butuh), like (suka), love (cinta), hate (benci), prefer (lebih suka).",
                        "Contoh benar: 'I need a break right now' (bukan 'I am needing').",
                        "Contoh benar: 'Do you know what I mean?' (bukan 'Are you knowing').",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "3. Tiga Cara Manusia Membicarakan Masa Depan",
                    paragraphs: vec![
                        "Penutur asli tidak hanya memakai 'will' untuk masa depan. Pilihan kata mereka menunjukkan seberapa matang rencana tersebut:",
                    ],
                    bullets: vec![
                        "Will ('ll) → Keputusan spontan saat itu juga, janji, atau tawaran bantuan: 'The doorbell is ringing—I'll get it!'",
                        "Going to (gonna) → Niat dan rencana yang sudah dipikirkan sebelum berbicara, atau prediksi berdasarkan bukti nyata: 'Look at those black clouds, it's going to pour!'",
                        "Present Continuous (am/is/are + -ing) → Jadwal pasti yang sudah dikunci dengan orang lain (seperti janji temu atau tiket): 'I'm meeting Raka at 7 PM tonight.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Satu Cerita dalam 5 Perspektif Waktu",
                    headers: vec!["Tense", "Sinyal Waktu", "Contoh Kalimat Alami", "Nuansa Makna"],
                    rows: vec![
                        vec!["Simple Present", "usually, every day", "I save a portion of my salary every month.", "Kebiasaan & prinsip hidup"],
                        vec!["Present Continuous", "right now, at the moment", "I'm reviewing my monthly budget right now.", "Sedang dikerjakan detik ini"],
                        vec!["Simple Past", "yesterday, 2 hours ago", "I paid all my boarding house bills yesterday.", "Sudah tuntas di masa lalu"],
                        vec!["Present Perfect", "already, just, ever, yet", "I've just transferred the money via mobile banking.", "Baru saja selesai, efeknya terasa sekarang"],
                        vec!["Going to / Will", "tonight, next week", "I'm going to invest in blue-chip stocks next week.", "Rencana yang sudah disiapkan"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I usually wake up at 5 AM, but today I overslept because my shift starts later.",
                    phonetic: "ai yu-zhu-a-li weik ap et faiv ei-em, bat tu-dei ai ou-ver-slept bi-koz mai shift starts lei-ter",
                    id: "Aku biasanya bangun jam 5 pagi, tapi hari ini aku kesiangan karena shift-ku mulai lebih siang.",
                    context: "Menggabungkan kebiasaan (wake up) dengan kejadian lampau hari ini (overslept)",
                },
                ExampleSentence {
                    en: "Sorry I can't talk right now—I'm helping a customer at the register.",
                    phonetic: "so-ri ai kant tok rait nau—aim hel-ping e kas-to-mer et dhe re-jis-ter",
                    id: "Maaf aku nggak bisa ngobrol sekarang—aku lagi ngelayanin pelanggan di kasir.",
                    context: "Present Continuous untuk aktivitas yang sedang terjadi saat menelepon/chat",
                },
                ExampleSentence {
                    en: "Have you ever eaten authentic wood-fired pizza before?",
                    phonetic: "hav yu e-ver ii-ten o-then-tik wud-fai-erd pit-sa bi-for",
                    id: "Apakah kamu pernah makan pizza panggang kayu bakar asli sebelumnya?",
                    context: "Present Perfect memakai 'ever' untuk menanyakan pengalaman seumur hidup",
                },
                ExampleSentence {
                    en: "I haven't finished debugging the login page yet, so I'll deploy it tomorrow.",
                    phonetic: "ai ha-vent fi-nisht di-ba-ging dhe lo-gin peij yet, so ail di-ploi it tu-mo-rou",
                    id: "Aku belum selesai nge-debug halaman login-nya, jadi bakal aku deploy besok aja.",
                    context: "'Haven't ... yet' (belum sampai sekarang) + keputusan spontan 'I'll'",
                },
                ExampleSentence {
                    en: "We're grabbing coffee after work tonight—do you want to tag along?",
                    phonetic: "wir gre-bing ko-fi af-ter werk tu-nait—du yu wont tu teg e-long",
                    id: "Kami mau ngopi bareng pulang kerja malam ini—kamu mau ikut gabung?",
                    context: "Present Continuous ('We're grabbing') untuk rencana malam ini yang sudah pasti",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengecek Progres Proyek & Rencana Malam Minggu",
                lines: vec![
                    DialogueLine {
                        speaker: "Bima",
                        en: "Hey man, have you wrapped up your morning shift yet?",
                        id: "Hei bro, kamu udah kelar shift paginya belum?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yeah, I clocked out about twenty minutes ago. I'm walking back to my kos right now.",
                        id: "Udah, aku absen pulang sekitar dua puluh menit lalu. Sekarang lagi jalan balik ke kos.",
                    },
                    DialogueLine {
                        speaker: "Bima",
                        en: "Nice! Did you manage to fix that API bug you were talking about yesterday?",
                        id: "Mantap! Kamu berhasil benerin bug API yang kamu omongin kemarin nggak?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I actually solved it last night! It turned out to be a tiny typo in the route handler.",
                        id: "Beneran udah beres tadi malam! Ternyata cuma salah ketik kecil di route handler-nya.",
                    },
                    DialogueLine {
                        speaker: "Bima",
                        en: "Classic! So, what are you going to do tonight? Are you resting or coding again?",
                        id: "Klasik banget! Terus, malam ini kamu mau ngapain? Istirahat atau ngoding lagi?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I'm going to take a nap first, and then I'll probably add a few more chapters to my English app.",
                        id: "Aku mau tidur siang dulu, habis itu kayaknya bakal nambahin beberapa bab lagi ke aplikasi bahasa Inggrisku.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I have visited Semarang last month.",
                    right: "I visited Semarang last month.",
                    reason: "Begitu ada keterangan waktu lampau yang spesifik ('last month', 'yesterday', 'in 2025'), Present Perfect tidak boleh dipakai—wajib gunakan Simple Past (visited).",
                },
                MistakeItem {
                    wrong: "I am knowing the answer now.",
                    right: "I know the answer now.",
                    reason: "'Know' adalah State Verb (kata kerja keadaan mental), sehingga tidak memakai bentuk '-ing'.",
                },
                MistakeItem {
                    wrong: "She didn't went to work yesterday.",
                    right: "She didn't go to work yesterday.",
                    reason: "Setelah 'didn't', kata kerja harus kembali ke bentuk dasar murni (Verb 1: 'go'), bukan Verb 2 ('went').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih kalimat yang paling tepat untuk kejadian yang baru saja selesai tanpa menyebut jam spesifik:",
                    options: vec![
                        "I just finish my dinner.",
                        "I have just finished my dinner.",
                        "I am just finished my dinner.",
                        "I have just finish my dinner.",
                    ],
                    answer_index: 1,
                    explanation: "Present Perfect ('have just finished') digunakan untuk tindakan yang baru saja selesai dan masih terasa efeknya sekarang.",
                },
                QuizItem {
                    question: "Temanmu berkata 'My bag is super heavy!' dan kamu spontan menawarkan bantuan. Jawaban paling alami:",
                    options: vec![
                        "I am going to carry it for you.",
                        "I'll carry it for you!",
                        "I carry it for you.",
                        "I have carried it for you.",
                    ],
                    answer_index: 1,
                    explanation: "Keputusan dan tawaran spontan yang muncul detik itu juga menggunakan 'will' ('I'll').",
                },
            ],
        },
        Chapter {
            id: 4,
            part: "Bagian I • Fondasi Tata Bahasa & Pola Pikir",
            number_label: "Bab 04",
            title: "Irregular Verbs & Modal Verbs (Nuansa Sopan & Kemungkinan)",
            subtitle: "Cara menghafal kata kerja tak beraturan lewat pola bunyi serta memakai can, could, should, must, might, dan would untuk terdengar berkelas.",
            level: "Dasar - Menengah",
            read_minutes: 12,
            core_analogy: "Modal Verbs (can, could, will, would, should, must, might) ibarat 'filter emosi' di depan kata kerja. Kata kerja dasarnya tetap sama—misalnya 'help'—tapi begitu diberi filter, rasanya berubah total: 'Can you help?' (santai), 'Could you help?' (sopan), 'You should help' (saran), 'You must help' (wajib).",
            sections: vec![
                SectionBlock {
                    heading: "1. Lima Modal Verbs Harian & Perbedaan Tingkat Kesopanannya",
                    paragraphs: vec![
                        "Orang Indonesia sering terdengar terlalu galak atau terlalu menuntut saat berbicara bahasa Inggris bukan karena niat buruk, melainkan karena terlalu sering memakai 'want' dan kalimat perintah langsung. Dengan menguasai Modal Verbs, kamu bisa menyesuaikan nada bicaramu kepada teman akrab, rekan kerja, maupun pelanggan.",
                        "Ingat satu aturan besi: setelah Modal Verb, kata kerja di belakangnya SELALU kembali ke bentuk polos tanpa baju (Verb 1 murni). Tidak pernah ada tambahan -s, -ed, -ing, atau 'to'.",
                    ],
                    bullets: vec![
                        "Can vs Could (Kemampuan & Permintaan Tolong): 'Can you send the link?' (untuk teman dekat) vs 'Could you please send the link?' (untuk rekan kerja, atasan, atau orang asing).",
                        "Want vs Would like (Keinginan): 'I want a burger' terdengar seperti anak kecil menuntut; 'I'd like a double cheeseburger, please' terdengar dewasa dan ramah.",
                        "Should vs Had better (Saran vs Peringatan Halus): 'You should back up your database' (saran baik) vs 'You'd better save your work before the battery dies!' (saran mendesak kalau tidak mau kena masalah).",
                        "Must vs Have to (Kewajiban Internal vs Aturan Luar): 'I must sleep early tonight' (kesadaran diri sendiri) vs 'I have to wear a uniform at work' (aturan perusahaan).",
                        "Might / May (Kemungkinan 50:50): 'It might rain later, so bring a raincoat.' (Mungkin nanti hujan, jadi bawa jas hujan.)",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Aturan Emas Modal Verbs",
                            formula: "Subject + Modal (can/could/should/must/might/would) + Verb 1 Murni",
                            note: "Benar: He might come late. | Salah: He might comes late / He might to come late.",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Rahasia Menghafal Irregular Verbs Lewat Kelompok Bunyi",
                    paragraphs: vec![
                        "Jangan pernah menghafal daftar 200 Irregular Verbs secara alfabetis (A sampai Z)—otak manusia akan cepat bosan karena bunyinya acak. Penutur asli menguasainya secara alami karena kata-kata tersebut punya rima atau pola perubahan vokal yang mirip.",
                        "Cukup kelompokkan ke dalam empat keluarga bunyi berikut, dan kamu akan langsung mengingat puluhan kata kerja sekaligus:",
                    ],
                    bullets: vec![
                        "Keluarga Kembar Tiga (V1 = V2 = V3): put-put-put, cut-cut-cut, cost-cost-cost, hit-hit-hit, let-let-let, read-read-read (ejaannya sama, tapi V2 & V3 dibaca 'red').",
                        "Keluarga Rima '-ought / -aught': buy → bought → bought | bring → brought → brought | think → thought → thought | catch → caught → caught | teach → taught → taught.",
                        "Keluarga Vokal I – A – U: drink → drank → drunk | sing → sang → sung | begin → began → begun | swim → swam → swum.",
                        "Keluarga Akhiran '-en': write → wrote → written | drive → drove → driven | take → took → taken | break → broke → broken | speak → spoke → spoken.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "20 Irregular Verbs Paling Vital dalam Kehidupan Sehari-hari",
                    headers: vec!["Verb 1 (Sekarang)", "Verb 2 (Lampau)", "Verb 3 (Sudah)", "Arti Indonesia"],
                    rows: vec![
                        vec!["be (am/is/are)", "was / were", "been", "berada / adalah"],
                        vec!["go", "went", "gone", "pergi"],
                        vec!["get", "got", "gotten / got", "mendapatkan / menjadi"],
                        vec!["make", "made", "made", "membuat"],
                        vec!["take", "took", "taken", "mengambil / membutuhkan waktu"],
                        vec!["come", "came", "come", "datang"],
                        vec!["see", "saw", "seen", "melihat"],
                        vec!["know", "knew", "known", "tahu / mengenal"],
                        vec!["think", "thought", "thought", "berpikir / mengira"],
                        vec!["give", "gave", "given", "memberi"],
                        vec!["find", "found", "found", "menemukan"],
                        vec!["tell", "told", "told", "memberi tahu / bercerita"],
                        vec!["buy", "bought", "bought", "membeli"],
                        vec!["bring", "brought", "brought", "membawa"],
                        vec!["pay", "paid", "paid", "membayar"],
                        vec!["send", "sent", "sent", "mengirim"],
                        vec!["spend", "spent", "spent", "menghabiskan (uang/waktu)"],
                        vec!["keep", "kept", "kept", "menyimpan / terus melakukan"],
                        vec!["write", "wrote", "written", "menulis"],
                        vec!["eat", "ate", "eaten", "makan"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Could you do me a quick favor and check if the promo banner is up?",
                    phonetic: "kud yu du mi e kwik fei-ver end chek if dhe pro-mo be-ner iz ap",
                    id: "Bisa minta tolong sebentar buat ngecek apakah spanduk promonya sudah terpasang?",
                    context: "'Could you do me a quick favor' adalah pembuka permintaan tolong yang sangat ramah",
                },
                ExampleSentence {
                    en: "I'd like a large iced americano with no sugar, please.",
                    phonetic: "aid laik e larj aist a-me-ri-ka-nou with nou shu-ger, pliiz",
                    id: "Saya pesan satu es americano ukuran besar tanpa gula, tolong.",
                    context: "Memesan minuman dengan sopan menggunakan 'I'd like...'",
                },
                ExampleSentence {
                    en: "You'd better leave now if you don't want to get stuck in rush-hour traffic.",
                    phonetic: "yud be-ter liiv nau if yu dount wont tu get stak in rash-au-er tre-fik",
                    id: "Sebaiknya kamu berangkat sekarang kalau nggak mau kejebak macet jam pulang kerja.",
                    context: "'You'd better' memberi peringatan praktis yang peduli",
                },
                ExampleSentence {
                    en: "I thought I had sent the email, but it was still sitting in my drafts folder!",
                    phonetic: "ai thot ai hed sent dhi i-meil, bat it woz stil si-ting in mai drafts foul-der",
                    id: "Aku kira aku udah ngirim email-nya, ternyata masih nongkrong di folder draf!",
                    context: "Memakai bentuk lampau 'thought' dan 'sent'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Memesan Makanan & Meminta Rekomendasi di Restoran",
                lines: vec![
                    DialogueLine {
                        speaker: "Server",
                        en: "Good evening! Welcome in. Would you like to see our specialty burger menu?",
                        id: "Selamat malam! Silakan masuk. Apakah Anda ingin melihat menu burger spesial kami?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yes, please! Actually, it's my first time here. What would you recommend?",
                        id: "Ya, boleh! Sebenarnya ini pertama kalinya saya ke sini. Apa yang Anda rekomendasikan?",
                    },
                    DialogueLine {
                        speaker: "Server",
                        en: "You should definitely try our Smoked Mozzarella Beef Burger. It's our bestseller.",
                        id: "Anda wajib banget coba Smoked Mozzarella Beef Burger kami. Itu menu terlaris kami.",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "That sounds awesome. I'd like one of those, and could I get extra fries on the side?",
                        id: "Kedengarannya mantap. Saya pesan satu itu, dan bolehkah saya tambah kentang goreng ekstra?",
                    },
                    DialogueLine {
                        speaker: "Server",
                        en: "Of course! And what could I get you to drink?",
                        id: "Tentu saja! Dan Anda mau minum apa?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Just an iced lemon tea, please. Oh, and could you make sure there are no pickles in the burger?",
                        id: "Es teh lemon saja, tolong. Oh, dan boleh tolong pastikan tidak pakai acar di dalam burgernya?",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "He must goes to the bank today.",
                    right: "He must go to the bank today. / He has to go to the bank today.",
                    reason: "Setelah modal verb ('must', 'can', 'should'), kata kerja tidak pernah ditambah '-s' meskipun subjeknya 'He'.",
                },
                MistakeItem {
                    wrong: "I buyed a new USB cable yesterday.",
                    right: "I bought a new USB cable yesterday.",
                    reason: "'Buy' bukan regular verb; bentuk lampaunya adalah 'bought'.",
                },
                MistakeItem {
                    wrong: "Can you to help me carry these boxes?",
                    right: "Can you help me carry these boxes?",
                    reason: "Jangan menyisipkan kata 'to' setelah modal verb 'can'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah kalimat yang paling tepat untuk meminta tolong kepada rekan kerja dengan sopan?",
                    options: vec![
                        "You must check this receipt for me.",
                        "Could you please double-check this receipt for me?",
                        "Can you to double-check this receipt?",
                        "I want you double-check this receipt.",
                    ],
                    answer_index: 1,
                    explanation: "'Could you please + Verb 1' adalah cara meminta bantuan yang paling sopan dan alami di tempat kerja.",
                },
                QuizItem {
                    question: "Bentuk Verb 2 dan Verb 3 yang benar untuk kata kerja 'bring' (membawa) adalah:",
                    options: vec![
                        "bringed - bringed",
                        "brought - brought",
                        "bought - bought",
                        "brang - brung",
                    ],
                    answer_index: 1,
                    explanation: "'Bring' menjadi 'brought' (ada huruf 'r'), sedangkan 'bought' tanpa 'r' adalah bentuk lampau dari 'buy'.",
                },
            ],
        },
        Chapter {
            id: 5,
            part: "Bagian II • Presisi Makna, Detail & Struktur Kalimat",
            number_label: "Bab 05",
            title: "Artikel (A, An, The, Zero Article) & Benda Terhitung vs Tak Terhitung",
            subtitle: "Memahami cara otak penutur asli memandang benda tunggal, umum, dan tak terhitung agar kamu tidak lagi menambahkan -s di tempat yang salah.",
            level: "Menengah",
            read_minutes: 11,
            core_analogy: "Bayangkan kamu masuk ke toko elektronik: kalau kamu bilang 'I want to buy a charger' (pakai A), artinya charger merk apa saja yang penting berfungsi. Begitu kasir mengambilkan satu kotak di meja dan kamu menunjuknya: 'How much is the charger?' (pakai THE), benda itu kini sudah spesifik dan sama-sama kalian lihat!",
            sections: vec![
                SectionBlock {
                    heading: "1. Trik Bunyi 'A' vs 'An' dan Kapan Memakai 'The' vs Tanpa Artikel",
                    paragraphs: vec![
                        "Banyak pembelajar terpaku pada huruf tertulis (a, i, u, e, o) saat memilih 'a' atau 'an', lalu bingung saat bertemu kata seperti 'university' atau 'hour'. Padahal bahasa Inggris lahir sebagai bahasa lisan terlebih dahulu sebelum tulisan: telinga penutur asli hanya peduli pada BUNYI awal saat diucapkan!",
                        "Hal lain yang sama pentingnya adalah Zero Article (tidak memakai a, an, maupun the sama sekali). Saat kamu membicarakan sesuatu secara umum di seluruh dunia—misalnya menyukai kopi atau musik—jangan taruh 'the' di depannya.",
                    ],
                    bullets: vec![
                        "Bunyi Vokal → pakai AN: an apple, an email, an hour (dibaca 'au-er'), an honest mistake (dibaca 'o-nest'), an MP3 file (dibaca 'em-pi-thrii').",
                        "Bunyi Konsonan → pakai A: a burger, a shift, a university (dibaca 'yu-ni-ver-si-ti' — bunyi 'y'), a one-way ticket (dibaca 'wan' — bunyi 'w').",
                        "Pakai THE saat benda sudah jelas/spesifik atau hanya ada satu: 'Close the door, please', 'The sun is super bright today', 'The app I built is live'.",
                        "TANPA Artikel (Zero Article) untuk konsep umum jamak/tak terhitung: 'I love coffee' (kopi secara umum), bukan 'I love the coffee' (kecuali maksudmu kopi spesifik di cangkir itu).",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Countable vs Uncountable Nouns & Satuan Takarannya",
                    paragraphs: vec![
                        "Dalam logika bahasa Inggris, benda dibagi menjadi dua: yang bisa dihitung jarimu satu per satu (1 burger, 2 burgers) dan yang berupa massa, cairan, bubuk, atau konsep abstrak (water, rice, sugar, money, information, advice, equipment, feedback).",
                        "Kata benda tak terhitung (Uncountable) tidak pernah punya bentuk jamak—jadi kata 'informations', 'equipments', atau 'advices' dianggap tidak ada. Jika ingin menghitungnya, bungkuslah dengan wadah atau satuan takaran!",
                    ],
                    bullets: vec![
                        "Many & A few (untuk benda bisa dihitung): 'How many customers came in?' / 'I have a few questions.'",
                        "Much & A little (untuk benda tak terhitung): 'How much time do we have?' / 'Just add a little sugar.'",
                        "Jurus Aman 'A lot of / Lots of': Bisa dipakai untuk KEDUANYA! 'A lot of friends' (benar) dan 'A lot of money' (juga benar).",
                        "Membungkus benda tak terhitung: 'a piece of advice' (sebuah saran), 'two bottles of mineral water', 'some useful information'.",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Cara Menghitung Uncountable Nouns",
                            formula: "Jumlah + Satuan Wadah + of + Uncountable Noun (tanpa -s)",
                            note: "Contoh: two cups of coffee, a piece of feedback, three slices of pizza.",
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kata Benda Jebakan yang Tak Terhitung dalam Bahasa Inggris",
                    headers: vec!["Kata Benda", "❌ Bentuk Salah", "✅ Bentuk Natural yang Benar", "Arti"],
                    rows: vec![
                        vec!["Information", "many informations", "a lot of information / some info", "Informasi"],
                        vec!["Advice", "an advice / two advices", "a piece of advice / some advice", "Saran / nasihat"],
                        vec!["Money", "many moneys", "a lot of money / how much money", "Uang"],
                        vec!["Equipment", "new equipments", "new equipment / pieces of equipment", "Peralatan"],
                        vec!["Traffic", "many traffics", "heavy traffic / a lot of traffic", "Lalu lintas / kemacetan"],
                        vec!["Homework / Work", "many homeworks", "a lot of homework / so much work", "PR / pekerjaan"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I ordered a cheeseburger and an iced tea. The burger came out in just five minutes!",
                    phonetic: "ai or-derd e chiiz-ber-ger end an aist ti. dhe ber-ger keim aut in jast faiv mi-nits",
                    id: "Aku pesan satu cheeseburger dan satu es teh. Burgernya keluar cuma dalam lima menit!",
                    context: "Kalimat pertama memperkenalkan benda ('a cheeseburger'), kalimat kedua merujuk benda yang sama ('The burger')",
                },
                ExampleSentence {
                    en: "My mentor gave me a great piece of advice about managing my monthly savings.",
                    phonetic: "mai men-tor geiv mi e greit piis ov ed-vais e-baut me-ne-jing mai manth-li sei-vingz",
                    id: "Mentorku ngasih saran yang bagus banget soal cara mengatur tabungan bulananku.",
                    context: "Memakai 'a piece of advice' karena 'advice' tidak bisa memakai 'an'",
                },
                ExampleSentence {
                    en: "It took me about an hour to figure out why the server wasn't responding.",
                    phonetic: "it tuk mi e-baut an au-er tu fi-ger aut wai dhe ser-ver wo-zent ri-spon-ding",
                    id: "Butuh waktu sekitar satu jam buat nemuin kenapa server-nya nggak merespons.",
                    context: "'Hour' dimulai dengan bunyi vokal 'au', jadi wajib memakai 'an'",
                },
                ExampleSentence {
                    en: "How much storage space is left on your Android device?",
                    phonetic: "hau mach sto-rij speis iz left on yor en-droid di-vais",
                    id: "Berapa banyak ruang penyimpanan yang tersisa di perangkat Android-mu?",
                    context: "'Storage space' bersifat tak terhitung sehingga menggunakan 'How much'",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengecek Stok Barang & Peralatan di Toko",
                lines: vec![
                    DialogueLine {
                        speaker: "Supervisor",
                        en: "Hey Haikal, could you check how much thermal receipt paper we have left?",
                        id: "Hei Haikal, bisa tolong cek berapa banyak kertas struk termal yang tersisa?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Sure! Let me look inside the drawer. Hmm, we only have a few rolls left—maybe four.",
                        id: "Siap! Biar aku lihat di dalam laci. Hmm, kita cuma punya beberapa gulung tersisa—mungkin empat.",
                    },
                    DialogueLine {
                        speaker: "Supervisor",
                        en: "Okay, good thing you checked. What about cold mineral water in the chiller?",
                        id: "Oke, untung kamu cek. Gimana dengan air mineral dingin di lemari pendingin?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "We still have a lot of bottles in the back storage, so I'll restock the chiller before the afternoon rush.",
                        id: "Kita masih punya banyak botol di gudang belakang, jadi bakal aku isi ulang chiller-nya sebelum jam ramai sore.",
                    },
                    DialogueLine {
                        speaker: "Supervisor",
                        en: "Awesome, thanks a lot! Oh, and if you need any help with the promo recap, just let me know.",
                        id: "Mantap, makasih banyak! Oh, dan kalau kamu butuh bantuan soal rekap promo, kabari aja ya.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I need to buy new equipments for my room.",
                    right: "I need to buy new equipment for my room.",
                    reason: "'Equipment' adalah uncountable noun (selalu tunggal, tanpa '-s').",
                },
                MistakeItem {
                    wrong: "She studies at an university in Semarang.",
                    right: "She studies at a university in Semarang.",
                    reason: "Kata 'university' diawali bunyi konsonan 'yu', sehingga memakai 'a', bukan 'an'.",
                },
                MistakeItem {
                    wrong: "I like the music very much.",
                    right: "I like music very much.",
                    reason: "Saat membicarakan musik secara umum (bukan lagu spesifik), jangan memakai 'the'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi kalimat: 'Can you give me ___ honest opinion about my website design?'",
                    options: vec!["a", "an", "many", "few"],
                    answer_index: 1,
                    explanation: "Huruf 'h' pada 'honest' tidak diucapkan (dibaca 'o-nest'), sehingga diawali bunyi vokal dan memakai 'an'.",
                },
                QuizItem {
                    question: "Manakah kalimat yang benar secara tata bahasa?",
                    options: vec![
                        "We received many useful feedbacks.",
                        "We received a lot of useful feedback.",
                        "We received much useful feedbacks.",
                        "We received a few useful feedback.",
                    ],
                    answer_index: 1,
                    explanation: "'Feedback' adalah kata benda tak terhitung (tanpa -s), dan 'a lot of' cocok untuk menjelaskannya.",
                },
            ],
        },
        Chapter {
            id: 6,
            part: "Bagian II • Presisi Makna, Detail & Struktur Kalimat",
            number_label: "Bab 06",
            title: "Adjectives, Adverbs, Nuansa Emosi (-ed vs -ing) & Perbandingan",
            subtitle: "Mendeskripsikan benda dan perasaan secara hidup, membedakan 'bored vs boring', serta membandingkan pilihan dengan nuansa intensitas yang tepat.",
            level: "Menengah",
            read_minutes: 12,
            core_analogy: "Perbedaan kata sifat berakhiran '-ing' dan '-ed' itu seperti pemancar dan penerima sinyal: '-ing' adalah SUMBER penyebab perasaan (filmnya membosankan = boring), sedangkan '-ed' adalah PERASAAN yang kamu rasakan di dalam hati (kamu merasa bosan = bored).",
            sections: vec![
                SectionBlock {
                    heading: "1. Perbedaan Vital '-ing' vs '-ed' untuk Emosi Manusia",
                    paragraphs: vec![
                        "Salah satu kesalahan yang paling sering memicu salah paham lucu bagi penutur asli adalah tertukar memakai '-ing' dan '-ed'. Kalau kamu berkata 'I am boring', kamu sedang mengaku kepada lawan bicara bahwa dirimu adalah orang yang membosankan!",
                        "Biasakan mengecek arah perasaannya sebelum berbicara: apakah benda/situasi itu yang memancarkan sifat, ataukah kamu yang sedang mengalami emosi tersebut?",
                    ],
                    bullets: vec![
                        "Boring (membosankan) vs Bored (merasa bosan): 'This long meeting is boring, so everyone looks bored.'",
                        "Tiring (melelahkan) vs Tired (merasa lelah): 'Working a double shift is tiring, so I'm really tired.'",
                        "Confusing (membingungkan) vs Confused (merasa bingung): 'That error message is confusing; I'm totally confused.'",
                        "Exciting (seru/menyenangkan) vs Excited (bersemangat): 'Launching a new app is exciting, and I'm super excited!'",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Adjectives vs Adverbs: Kata Sifat vs Cara Melakukan Aksi",
                    paragraphs: vec![
                        "Adjective (kata sifat) menjelaskan BENDA atau ORANG ('a fast server', 'good code'). Sementara Adverb (kata keterangan) menjelaskan BAGAIMANA sebuah aksi dilakukan ('The server runs fast', 'He codes well').",
                        "Sebagian besar Adverb dibentuk dengan menambahkan '-ly' di belakang Adjective (quick → quickly, careful → carefully, smooth → smoothly). Namun ada beberapa kata pengecualian wajib yang sering membuat orang terpeleset:",
                    ],
                    bullets: vec![
                        "Good (Adjective) → Well (Adverb): 'She is a good speaker' (benda) vs 'She speaks English really well' (aksi).",
                        "Fast, Hard, Late (Bentuknya SAMA untuk Adjective & Adverb): 'He is a hard worker' & 'He works hard' — JANGAN pakai 'hardly', karena 'hardly' artinya 'hampir tidak'!",
                        "Lately juga bukan bentuk adverb dari 'late'—'lately' artinya 'akhir-akhir ini' ('I've been super busy lately').",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "3. Membandingkan Pilihan dengan Nuansa Intensitas",
                    paragraphs: vec![
                        "Manusia jarang membandingkan sesuatu secara datar. Kita sering menambahkan bumbu penegas untuk menunjukkan apakah bedanya tipis ('a bit / slightly') atau bedanya langit dan bumi ('much / way / far').",
                    ],
                    bullets: vec![
                        "1 suku kata (+ -er): 'Rust is way faster than interpreted scripts.' ('way' = jauh lebih, sangat populer di percakapan santai).",
                        "2+ suku kata (more ...): 'This chair is a bit more comfortable than the old one.' ('a bit' = sedikit lebih).",
                        "Superlative (Paling / Ter-): Wajib pakai 'the' → 'This is by far the best burger in town!' ('by far' = sejauh ini yang paling...).",
                        "Perbandingan setara (as ... as): 'Coding on a phone isn't as hard as people think.' (Ngoding di HP nggak sesulit yang orang kira.)",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Formula Perbandingan Percakapan Alami",
                            formula: "A + is + [way / much / a bit] + [Adj-er / more Adj] + than + B",
                            note: "Contoh: Morning shifts are way better than night shifts for my sleep schedule.",
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Pasangan Kata Sifat Emosi (-ing vs -ed)",
                    headers: vec!["Sumber Sifat (-ing)", "Perasaan yang Dialami (-ed)", "Contoh Kalimat Kontras"],
                    rows: vec![
                        vec!["boring (membosankan)", "bored (bosan)", "The lecture was boring, so I felt bored."],
                        vec!["tiring (melelahkan)", "tired (lelah)", "It was a tiring day, and now I'm tired."],
                        vec!["confusing (membingungkan)", "confused (bingung)", "The instructions are confusing; I'm confused."],
                        vec!["annoying (menyebalkan)", "annoyed (kesal)", "Slow Wi-Fi is annoying; it makes me annoyed."],
                        vec!["amazing (menakjubkan)", "amazed (takjub)", "The animation is amazing; users were amazed."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "The 60fps page-turning animation runs super smoothly on mobile browsers.",
                    phonetic: "dhe siks-ti ef-pi-es peij-ter-ning e-ni-mei-shon ranz su-per smuuth-li on mo-bail brau-zerz",
                    id: "Animasi membalik halaman 60fps itu berjalan sangat mulus di browser ponsel.",
                    context: "Memakai adverb 'smoothly' untuk menjelaskan cara animasi berjalan ('runs')",
                },
                ExampleSentence {
                    en: "I've been working really hard lately to grow my savings and learn new skills.",
                    phonetic: "aiv biin wer-king ri-li hard leit-li tu grou mai sei-vingz end lern nyu skilz",
                    id: "Akhir-akhir ini aku bekerja sangat keras buat nambah tabungan dan belajar skill baru.",
                    context: "'Hard' = dengan keras; 'lately' = akhir-akhir ini",
                },
                ExampleSentence {
                    en: "Combo B is slightly more expensive, but the portion is way bigger than Combo A.",
                    phonetic: "kom-bo bi iz slait-li mor eks-pen-siv, bat dhe por-shon iz wei bi-ger dhan kom-bo ei",
                    id: "Paket B sedikit lebih mahal, tapi porsinya jauh lebih besar daripada Paket A.",
                    context: "Mengontraskan perbedaan kecil ('slightly') dengan perbedaan besar ('way')",
                },
                ExampleSentence {
                    en: "This beef patty is by far the juiciest burger I've ever tasted in Semarang.",
                    phonetic: "dhis biif pe-ti iz bai far dhe juu-si-est ber-ger aiv e-ver teis-ted in Se-ma-rang",
                    id: "Patty daging sapi ini sejauh ini adalah burger paling juicy yang pernah aku coba di Semarang.",
                    context: "Memakai 'by far the + superlative' untuk pujian maksimal",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membandingkan Dua Paket Menu & Pengalaman Aplikasi",
                lines: vec![
                    DialogueLine {
                        speaker: "Andi",
                        en: "Man, you look exhausted. Was today's shift particularly tiring?",
                        id: "Bro, kamu kelihatan capek banget. Shift hari ini lumayan melelahkan ya?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yeah, it was pretty hectic because a big promo started today. Plus, I've been sleeping late lately.",
                        id: "Iya, lumayan sibuk banget soalnya ada promo besar mulai hari ini. Ditambah lagi aku tidur larut akhir-akhir ini.",
                    },
                    DialogueLine {
                        speaker: "Andi",
                        en: "I feel you. Hey, let's order some food. Is the double cheese combo better than the BBQ one?",
                        id: "Aku paham rasanya. Eh, ayo pesan makan. Paket double cheese lebih enak daripada yang BBQ nggak?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Honestly, the BBQ one is a bit sweeter, while the double cheese is way richer and more filling.",
                        id: "Jujur, yang BBQ agak lebih manis, sedangkan double cheese jauh lebih gurih dan lebih ngenyangin.",
                    },
                    DialogueLine {
                        speaker: "Andi",
                        en: "Double cheese it is, then! And good news—the app says delivery is faster than usual tonight.",
                        id: "Kalau gitu pilih double cheese aja! Dan kabar baik—aplikasinya bilang pengantarannya lebih cepat dari biasanya malam ini.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I am so boring when there are no customers.",
                    right: "I get so bored when there are no customers.",
                    reason: "Kamu yang merasakan bosan ('bored'), bukan dirimu yang membosankan ('boring').",
                },
                MistakeItem {
                    wrong: "He speaks English very good.",
                    right: "He speaks English very well.",
                    reason: "Untuk menjelaskan kata kerja 'speaks', gunakan adverb 'well', bukan adjective 'good'.",
                },
                MistakeItem {
                    wrong: "This new phone is more faster than my old one.",
                    right: "This new phone is much faster than my old one.",
                    reason: "Jangan menggabungkan 'more' dengan akhiran '-er'. Gunakan 'much' atau 'way' untuk penekanan.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih kata yang tepat: 'The documentation was really ___, so I felt ___ at first.'",
                    options: vec![
                        "confused / confusing",
                        "confusing / confused",
                        "confuse / confused",
                        "confusing / confusing",
                    ],
                    answer_index: 1,
                    explanation: "Dokumentasinya yang membingungkan ('confusing'), sehingga pembacanya merasa bingung ('confused').",
                },
                QuizItem {
                    question: "Apa perbedaan makna antara 'He works hard' dan 'He hardly works'?",
                    options: vec![
                        "Keduanya berarti dia bekerja sangat keras.",
                        "'Works hard' = bekerja keras; 'Hardly works' = hampir tidak pernah bekerja.",
                        "'Hardly works' lebih sopan daripada 'works hard'.",
                        "'Works hard' untuk masa lalu, 'hardly works' untuk sekarang.",
                    ],
                    answer_index: 1,
                    explanation: "'Hard' adalah kata keterangan yang berarti dengan giat/keras, sedangkan 'hardly' berarti hampir tidak.",
                },
            ],
        },
        Chapter {
            id: 7,
            part: "Bagian II • Presisi Makna, Detail & Struktur Kalimat",
            number_label: "Bab 07",
            title: "Trik Piramida Preposisi (IN, ON, AT) & Arah Gerakan",
            subtitle: "Menguasai logika ruang dan waktu penutur asli tanpa menghafal ratusan aturan terpisah, termasuk pengecualian transportasi dan layar digital.",
            level: "Dasar - Menengah",
            read_minutes: 10,
            core_analogy: "Bayangkan sebuah piramida terbalik: bagian atas paling LEBAR dan UMUM memakai IN (tahun, bulan, kota, ruangan tertutup), bagian tengah lebih SPESIFIK memakai ON (hari, tanggal, nama jalan, permukaan), dan ujung bawah paling TAJAM dan PRESISI memakai AT (jam tepat, titik pertemuan spesifik).",
            sections: vec![
                SectionBlock {
                    heading: "1. Satu Logika Piramida untuk Waktu dan Tempat",
                    paragraphs: vec![
                        "Alasan utama pembelajar sering tertukar antara 'in', 'on', dan 'at' adalah karena menerjemahkan ketiganya sebagai 'di' atau 'pada'. Padahal bagi penutur asli, ketiga kata ini menggambarkan dimensi ruang:",
                    ],
                    bullets: vec![
                        "IN (Di dalam kotak besar / rentang panjang): in 2026, in December, in the morning, in 10 minutes (dalam 10 menit lagi) | in Indonesia, in Semarang, in my boarding room, in a car.",
                        "ON (Menempel di permukaan / garis hari): on Monday, on December 7th, on weekends, on time (tepat waktu) | on Anjasmoro Street, on the table, on the 2nd floor, on my phone / on Instagram.",
                        "AT (Titik koordinat tepat): at 6:00 AM, at noon, at midnight, at night | at the store, at the register, at the bus stop, at 45 Wr. Supratman Street.",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Pengecualian Unik: Transportasi & Layar Digital",
                    paragraphs: vec![
                        "Pernahkah kamu bertanya-tanya kenapa kita bilang 'in a car' tapi 'on a bus', 'on a train', dan 'on a plane'? Logika manusianya sangat masuk akal: jika kamu bisa berdiri dan berjalan di dalam kendaraan itu (bus, kereta, pesawat, kapal), penutur asli memandangnya sebagai lantai permukaan—sehingga memakai 'ON'!",
                        "Hal yang sama berlaku untuk semua dunia digital dan layar: segala sesuatu yang tampil di layar HP, laptop, website, atau TV selalu dianggap menempel di permukaan kaca, sehingga memakai 'ON'.",
                    ],
                    bullets: vec![
                        "Bisa berdiri/berjalan di dalamnya → ON: on the bus, on the train, on a plane, on a motorbike (duduk di atasnya).",
                        "Harus membungkuk & duduk di ruang sempit → IN: in a car, in a taxi / GrabCar.",
                        "Dunia Digital & Media → ON: on my phone, on WhatsApp, on Vercel, on YouTube, on the screen.",
                        "Pengecualian waktu harian: in the morning, in the afternoon, in the evening — TAPI 'at night' (kecuali menyebut malam spesifik seperti 'on Friday night').",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "3. Preposisi Gerakan (Movement) agar Ceritamu Hidup",
                    paragraphs: vec![
                        "Saat bercerita tentang perjalanan atau aktivitas, tambahkan preposisi arah gerakan agar pendengar bisa membayangkan gerakannya:",
                    ],
                    bullets: vec![
                        "Into (masuk ke dalam) vs Out of (keluar dari): 'I walked into the store and took my phone out of my pocket.'",
                        "Across (menyeberangi) vs Through (melewati terowongan/kerumunan): 'Walk across the street, then go through the main gate.'",
                        "Toward / Towards (menuju ke arah): 'I'm heading toward the city center now.'",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Panduan Cepat Piramida IN – ON – AT",
                    headers: vec!["Preposisi", "Dimensi Waktu", "Dimensi Tempat", "Media & Transportasi"],
                    rows: vec![
                        vec!["IN", "in 2026, in December, in the morning, in 5 minutes", "in Semarang, in Central Java, in the kitchen", "in a car, in a taxi, in the book"],
                        vec!["ON", "on Monday, on 17 August, on my birthday, on weekends", "on Pamularsih Street, on the desk, on the wall", "on the bus, on a motorbike, on WhatsApp, on the web"],
                        vec!["AT", "at 06:30 AM, at lunch time, at midnight, at night", "at Alfamart, at home, at the counter, at the corner", "at the airport, at the station"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "My morning shift starts at 6:00 AM sharp, so I usually leave my kos at 5:30.",
                    phonetic: "mai mor-ning shift starts et siks ei-em sharp, so ai yu-zhu-a-li liiv mai kos et faiv ther-ti",
                    id: "Shift pagiku mulai jam 06.00 pagi teng, jadi aku biasanya berangkat dari kos jam 05.30.",
                    context: "'Sharp' setelah jam berarti tepat waktu (teng)",
                },
                ExampleSentence {
                    en: "I'm on my way home right now—I'll text you on WhatsApp as soon as I arrive.",
                    phonetic: "aim on mai wei houm rait nau—ail tekst yu on wats-ap ez suun ez ai e-raiv",
                    id: "Aku lagi di jalan pulang sekarang—nanti aku chat di WhatsApp begitu aku sampai.",
                    context: "'On my way' (di jalan) dan 'on WhatsApp' (platform digital)",
                },
                ExampleSentence {
                    en: "We live in Semarang, right on Anjasmoro Raya Street near the intersection.",
                    phonetic: "wi liv in Se-ma-rang, rait on An-jas-mo-ro Ra-ya Striit nir dhi in-ter-sek-shon",
                    id: "Kami tinggal di Semarang, tepatnya di Jalan Anjasmoro Raya dekat persimpangan.",
                    context: "Kota memakai 'in', nama jalan memakai 'on'",
                },
                ExampleSentence {
                    en: "I'll be done with this recap in ten minutes, then we can grab lunch.",
                    phonetic: "ail bi dan with dhis ri-kep in ten mi-nits, dhen wi ken greb lanch",
                    id: "Aku bakal kelar sama rekap ini dalam sepuluh menit lagi, habis itu kita bisa makan siang.",
                    context: "'In ten minutes' berarti 10 menit dari sekarang",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Mengatur Janji Ketemuan & Koordinasi Lokasi",
                lines: vec![
                    DialogueLine {
                        speaker: "Rizal",
                        en: "Hey, are we still meeting up on Saturday evening?",
                        id: "Hei, kita jadi ketemuan Sabtu malam kan?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Definitely! Let's meet at 7:00 PM at that new burger spot on Wr. Supratman Street.",
                        id: "Pasti dong! Ayo ketemu jam 7 malam di tempat burger baru di Jalan Wr. Supratman itu.",
                    },
                    DialogueLine {
                        speaker: "Rizal",
                        en: "Sounds great. Should I take a motorbike or a GrabCar?",
                        id: "Sip banget. Aku naik motor atau naik GrabCar aja ya?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "You'd better come on your motorbike—parking for cars on that street is super tight at night.",
                        id: "Mending kamu naik motor aja—parkir mobil di jalan itu sempit banget kalau malam.",
                    },
                    DialogueLine {
                        speaker: "Rizal",
                        en: "Good tip! I'll message you on WhatsApp once I'm on my way.",
                        id: "Saran bagus! Nanti aku kabari lewat WhatsApp begitu aku udah di jalan.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "See you in Friday night at 8 PM.",
                    right: "See you on Friday night at 8 PM.",
                    reason: "Begitu menyebut nama hari ('Friday'), meskipun diikuti kata 'night', wajib memakai 'on'.",
                },
                MistakeItem {
                    wrong: "I saw the promo in Instagram yesterday.",
                    right: "I saw the promo on Instagram yesterday.",
                    reason: "Semua aplikasi, media sosial, dan situs web memakai preposisi 'on'.",
                },
                MistakeItem {
                    wrong: "We arrived at Semarang early in the morning.",
                    right: "We arrived in Semarang early in the morning.",
                    reason: "Untuk tiba di kota atau negara, gunakan 'arrive in'. Gunakan 'arrive at' untuk gedung/titik kecil seperti 'arrive at the station'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Lengkapi kalimat: 'I read the article ___ my phone while I was ___ the bus.'",
                    options: vec!["in / in", "on / on", "at / in", "on / in"],
                    answer_index: 1,
                    explanation: "Layar HP ('on my phone') dan transportasi umum besar yang bisa diduduki/berjalan di dalamnya ('on the bus') sama-sama memakai 'on'.",
                },
                QuizItem {
                    question: "Manakah kalimat yang benar untuk menyatakan 'Saya akan sampai dalam 15 menit lagi'?",
                    options: vec![
                        "I'll be there at 15 minutes.",
                        "I'll be there in 15 minutes.",
                        "I'll be there on 15 minutes.",
                        "I'll be there within at 15 minutes.",
                    ],
                    answer_index: 1,
                    explanation: "'In + durasi waktu' ('in 15 minutes') digunakan untuk menunjukkan rentang waktu menuju kejadian di masa depan.",
                },
            ],
        },
        Chapter {
            id: 8,
            part: "Bagian II • Presisi Makna, Detail & Struktur Kalimat",
            number_label: "Bab 08",
            title: "Merangkai Kalimat Kompleks dengan Conjunctions & Transitions",
            subtitle: "Mengubah kalimat pendek yang patah-patah menjadi alur cerita yang matang, logis, dan enak didengar seperti orang dewasa.",
            level: "Menengah",
            read_minutes: 12,
            core_analogy: "Kalau kosakata adalah batu bata, maka kata penghubung (conjunctions) adalah semen dan engsel pintu. Tanpa engsel yang tepat, pikiranmu terdengar seperti daftar belanjaan yang terputus-putus; dengan engsel yang pas, argumen dan ceritamu mengalir mulus dari awal hingga kesimpulan.",
            sections: vec![
                SectionBlock {
                    heading: "1. Lima Hubungan Logika Utama dalam Percakapan",
                    paragraphs: vec![
                        "Saat pemula gugup berbicara, mereka cenderung memotong setiap ide menjadi kalimat pendek: 'I was tired. I had a shift. I still coded. I want to finish my app.' Secara tata bahasa benar, tapi terdengar seperti robot.",
                        "Bandingkan jika kamu menyambungnya dengan engsel logika: 'Even though I was tired after my shift, I still coded for an hour because I really wanted to finish my app.' Langsung terdengar jauh lebih cerdas dan manusiawi!",
                    ],
                    bullets: vec![
                        "Pertentangan Lembut vs Kontras Kuat: 'But' (tetapi, di tengah kalimat) | 'Although / Even though' (meskipun, boleh di depan atau tengah) | 'Whereas / While' (sedangkan, membandingkan dua hal berbeda).",
                        "Syarat & Batasan: 'If' (jika) | 'Unless' (kecuali jika / kalau tidak — penghemat kata yang sangat elegan!). Contoh: 'The server won't start unless you fix the syntax error.'",
                        "Urutan Waktu Presisi: 'As soon as' (begitu / segera setelah) | 'While' (selagi dua hal terjadi bersamaan) | 'Until' (sampai).",
                        "Penambah Ide & Penegasan di Awal Kalimat Baru: 'Besides' (lagipula / selain itu) | 'On top of that' (ditambah lagi) | 'In fact' (faktanya / sebenarnya).",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Pola 'Unless' (Menggantikan If ... not)",
                            formula: "Hasil Utama + unless + Syarat Positif",
                            note: "Contoh: You won't improve unless you speak out loud. (= if you don't speak out loud).",
                        },
                        FormulaBox {
                            label: "Kalimat Pengandaian Nyata (First Conditional)",
                            formula: "If + Simple Present, Subject + will / can / should + Verb 1",
                            note: "Contoh: If you practice 15 minutes a day, you'll notice huge progress in a month.",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Dua Kesalahan Penghubung yang Sering Bikin Kalimat Tabrakan",
                    paragraphs: vec![
                        "Dalam bahasa Indonesia, kita terbiasa berkata 'Meskipun harganya mahal, tapi saya tetap membelinya.' Jika diterjemahkan langsung ke bahasa Inggris ('Although it is expensive, but I still bought it'), kalimat itu bertabrakan karena sudah ada dua engsel untuk satu pintu!",
                    ],
                    bullets: vec![
                        "JANGAN gabungkan 'Although' dengan 'But' dalam satu kalimat. Pilih salah satu saja!",
                        "JANGAN gabungkan 'Because' dengan 'So' dalam satu kalimat ('Because it rained, so I stayed home' → SALAH. Cukup 'Because it rained, I stayed home' atau 'It rained, so I stayed home').",
                        "Gunakan tanda koma (,) jika kata penghubung (If, Although, When, Because) ditaruh di AWAL kalimat. Jika ditaruh di tengah, koma tidak diperlukan.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Peta Engsel Kalimat untuk Cerita yang Mengalir",
                    headers: vec!["Fungsi Logika", "Kata Penghubung", "Contoh Kalimat Manusiawi"],
                    rows: vec![
                        vec!["Pertentangan", "Even though / Although", "Even though my screen is small, I can code comfortably in Termux."],
                        vec!["Perbandingan Kontras", "Whereas / While", "Morning shifts end at 3 PM, whereas afternoon shifts run until 11 PM."],
                        vec!["Syarat Negatif", "Unless", "Don't deploy the code unless you've tested all API endpoints."],
                        vec!["Segera Setelah", "As soon as", "I'll send you the backup JSON file as soon as I get home."],
                        vec!["Tambahan Argumen", "On top of that / Besides", "The burger is affordable; on top of that, the portion is huge."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Even though I only have an hour of free time after work, I make sure to use it wisely.",
                    phonetic: "i-ven dhou ai oun-li hav an au-er ov frii taim af-ter werk, ai meik shur tu yuuz it waiz-li",
                    id: "Meskipun aku cuma punya satu jam waktu luang sepulang kerja, aku pastiin buat memakainya dengan bijak.",
                    context: "Memakai 'Even though' di awal kalimat diikuti tanda koma sebelum klausa utama",
                },
                ExampleSentence {
                    en: "I usually listen to lo-fi beats while I'm writing Python scripts at night.",
                    phonetic: "ai yu-zhu-a-li li-sen tu lou-fai biits wail aim rai-ting pai-thon skripts et nait",
                    id: "Aku biasanya dengerin musik lo-fi selagi nulis skrip Python di malam hari.",
                    context: "'While' menghubungkan dua aktivitas yang berjalan bersamaan",
                },
                ExampleSentence {
                    en: "The app won't save your progress unless you enable local storage permissions.",
                    phonetic: "dhi ep wount seiv yor pro-gres an-les yu i-nei-bel lou-kel sto-rij per-mi-shonz",
                    id: "Aplikasinya nggak bakal nyimpan progresmu kecuali kamu mengaktifkan izin penyimpanan lokal.",
                    context: "Penggunaan 'unless' yang ringkas dan profesional",
                },
                ExampleSentence {
                    en: "The new update fixed the lag; on top of that, it cut battery usage in half.",
                    phonetic: "dhe nyu ap-deit fikst dhe leg; on top ov dhat, it kat be-te-ri yu-sij in haf",
                    id: "Pembaruan baru itu memperbaiki lag-nya; ditambah lagi, itu memangkas pemakaian baterai jadi setengahnya.",
                    context: "'On top of that' memberi kesan antusias saat menambah poin positif",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Berdiskusi Soal Manajemen Waktu & Proyek Sampingan",
                lines: vec![
                    DialogueLine {
                        speaker: "Fajar",
                        en: "Honestly, I don't get how you juggle a full-time retail job and still build web apps.",
                        id: "Jujur, aku nggak ngerti gimana kamu bisa ngejalanin kerja ritel penuh waktu tapi masih sempat bikin aplikasi web.",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Well, it's mostly about routine. As soon as I get back to my room, I take a quick shower and rest for 30 minutes.",
                        id: "Ya, utamanya soal rutinitas sih. Begitu sampai kamar kos, aku langsung mandi cepat dan istirahat 30 menit.",
                    },
                    DialogueLine {
                        speaker: "Fajar",
                        en: "And you don't feel too drained to look at code after that?",
                        id: "Dan kamu nggak ngerasa terlalu terkuras buat ngelihatin kode setelah itu?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Sometimes I do! Even though I'm tired on busy days, I still try to write at least ten lines of code before bed.",
                        id: "Kadang iya sih! Meskipun aku capek di hari-hari sibuk, aku tetap usahain nulis minimal sepuluh baris kode sebelum tidur.",
                    },
                    DialogueLine {
                        speaker: "Fajar",
                        en: "That makes sense. Unless you stay consistent, big projects just stay as ideas forever.",
                        id: "Masuk akal banget. Kalau kamu nggak konsisten, proyek besar cuma bakal jadi ide selamanya.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Although the screen is small, but I love coding on it.",
                    right: "Although the screen is small, I love coding on it.",
                    reason: "Jangan memakai 'although' dan 'but' bersamaan dalam satu kalimat.",
                },
                MistakeItem {
                    wrong: "If it will rain tomorrow, we will cancel the trip.",
                    right: "If it rains tomorrow, we will cancel the trip.",
                    reason: "Di dalam klausa 'If', jangan gunakan 'will'—gunakan Simple Present ('rains') meskipun maksudnya besok.",
                },
                MistakeItem {
                    wrong: "Because I was hungry, so I ordered a large pizza.",
                    right: "Because I was hungry, I ordered a large pizza. / I was hungry, so I ordered a large pizza.",
                    reason: "Pilih salah satu antara 'Because' atau 'So', jangan dipakai ganda.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah kalimat yang paling tepat untuk menggantikan 'If you don't save the file, you will lose your changes'?",
                    options: vec![
                        "Unless you don't save the file, you will lose your changes.",
                        "Unless you save the file, you will lose your changes.",
                        "Although you save the file, you will lose your changes.",
                        "Whereas you save the file, you will lose your changes.",
                    ],
                    answer_index: 1,
                    explanation: "'Unless' sudah bermakna 'kecuali jika / jika tidak', sehingga diikuti kalimat positif ('you save').",
                },
                QuizItem {
                    question: "Pilih penggabungan kalimat yang bebas dari tabrakan kata penghubung:",
                    options: vec![
                        "Even though it was late, but he kept studying.",
                        "Because it was raining, so the street was empty.",
                        "While I was waiting for my order, I reviewed my English flashcards.",
                        "If he will come early, we can start now.",
                    ],
                    answer_index: 2,
                    explanation: "'While' menghubungkan dua kejadian bersamaan dengan struktur waktu yang tepat.",
                },
            ],
        },
        Chapter {
            id: 9,
            part: "Bagian III • Bahasa Manusia Nyata, Percakapan & Kefasihan",
            number_label: "Bab 09",
            title: "Percakapan Nyata: Ritel, Restoran, Small Talk & Reaksi Alami",
            subtitle: "Kumpulan kalimat siap pakai untuk transaksi harian, membantu pelanggan asing dengan percaya diri, serta merespons obrolan agar tidak canggung.",
            level: "Menengah - Mahir",
            read_minutes: 13,
            core_analogy: "Dalam percakapan nyata, orang yang fasih bukanlah yang hafal kata-kata kamus paling rumit, melainkan yang punya 'stok reaksi cepat' (seperti 'Fair enough', 'No worries', 'Makes sense') dan mampu menyampaikan maksud dengan ramah tanpa berbelit-belit.",
            sections: vec![
                SectionBlock {
                    heading: "1. Melayani Pelanggan Asing di Toko Ritel / Minimarket",
                    paragraphs: vec![
                        "Saat turis atau ekspatriat masuk ke toko di Semarang atau kota mana pun, mereka tidak mengharapkan pidato panjang—mereka hanya butuh bantuan yang jelas, sopan, dan ramah. Menguasai alur dari menyapa, menunjukkan rak, menjelaskan promo, hingga transaksi kasir akan membuatmu tampil sangat profesional.",
                    ],
                    bullets: vec![
                        "Menyapa dengan hangat: 'Hi there! Welcome in. Let me know if you're looking for anything specific.'",
                        "Menunjukkan arah rak: 'Cold drinks are right in the back corner, and snacks are on aisle three.'",
                        "Menjelaskan promo toko: 'Just so you know, this brand is on promo today—buy two, get one free.'",
                        "Saat produk kosong: 'I'm sorry, we're actually out of stock on that one right now, but we have a great alternative over here.'",
                        "Di kasir & pembayaran: 'Your total comes to forty-five thousand rupiah. Would you like a bag for that? Here's your receipt—have a great rest of your day!'",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Kustomisasi Pesanan di Restoran & Kafe",
                    paragraphs: vec![
                        "Saat memesan makanan di luar negeri atau restoran internasional, kita sering ingin mengubah sedikit komposisi menu (tanpa bawang, ekstra keju, atau saus dipisah). Gunakan kata kerja 'go easy on' (sedikit saja) atau 'hold the...' (tanpa...) agar terdengar seperti pelanggan lokal:",
                    ],
                    bullets: vec![
                        "Tanpa bahan tertentu: 'Could I get the burger, but hold the pickles?' atau 'No onions, please.'",
                        "Minta tambahan / saus terpisah: 'Can I get extra mozzarella on that, and put the chili sauce on the side?'",
                        "Makan di tempat vs bungkus: 'For here, please.' (makan di sini) vs 'To go, please.' (dibungkus).",
                        "Mengecek metode pembayaran: 'Do you guys take QRIS or contactless tap-to-pay?'",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "3. Reaksi Cepat (Conversational Fillers & Reactions) Biar Nggak Kaku",
                    paragraphs: vec![
                        "Pernahkah kamu mengobrol dengan orang asing lalu hanya menjawab 'Oh, okay' berkali-kali? Itu membuat percakapan terasa dingin. Tambahkan frasa reaksi manusiawi berikut untuk menunjukkan bahwa kamu mendengarkan dan terhubung secara emosional:",
                    ],
                    bullets: vec![
                        "'Makes sense.' → Masuk akal / paham banget kenapa begitu.",
                        "'Fair enough.' → Ya juga sih / setuju, masuk akal.",
                        "'No worries at all!' → Santai aja / nggak masalah sama sekali (pengganti 'It's okay' yang jauh lebih hangat).",
                        "'Sounds like a plan!' → Sip, setuju sama rencananya!",
                        "'That's wild!' / 'No way!' → Seriusan?! / Gila, keren atau mengejutkan banget!",
                        "'I'm down!' → Aku ikut! / Gas! (sangat populer untuk menyetujui ajakan santai).",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kamus Mini Situasi Ritel, Restoran & Transaksi",
                    headers: vec!["Ungkapan Nyata", "Situasi Pemakaian", "Arti Alami Indonesia"],
                    rows: vec![
                        vec!["For here or to go?", "Kasir restoran/kafe", "Makan di tempat atau dibungkus?"],
                        vec!["On the side", "Memesan makanan", "Disajikan terpisah (misal: saus dipisah)"],
                        vec!["We're out of stock", "Toko / minimarket", "Stok barangnya sedang habis"],
                        vec!["Do you have smaller bills?", "Pembayaran tunai", "Apakah ada uang pecahan lebih kecil?"],
                        vec!["Keep the change", "Pembayaran tunai", "Ambil saja kembaliannya"],
                        vec!["My card didn't go through", "Pembayaran gagal", "Kartu saya gagal terproses"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Just a heads-up, that item is part of our weekend promo—if you grab two, you get a discount.",
                    phonetic: "jast e hedz-ap, dhat ai-tem iz part ov au-er wiik-end pro-mo—if yu greb tu, yu get e dis-kaunt",
                    id: "Sekadar info ya, barang itu masuk promo akhir pekan kami—kalau ambil dua, Anda dapat diskon.",
                    context: "'Just a heads-up' adalah pembuka ramah sebelum memberi info penting ke pelanggan/teman",
                },
                ExampleSentence {
                    en: "Could I get the double cheeseburger to go, with the spicy sauce on the side?",
                    phonetic: "kud ai get dhe da-bel chiiz-ber-ger tu gou, with dhe spai-si sos on dhe said",
                    id: "Boleh saya pesan double cheeseburger dibungkus, dengan saus pedasnya dipisah?",
                    context: "Kalimat pemesanan makanan yang lengkap dan natural",
                },
                ExampleSentence {
                    en: "Sorry I kept you waiting—the queue at the register was crazy long!",
                    phonetic: "so-ri ai kept yu wei-ting—dhe kyu et dhe re-jis-ter woz krei-zi long",
                    id: "Maaf bikin kamu nunggu lama—antrean di kasir panjang banget tadi!",
                    context: "'Sorry I kept you waiting' adalah permintaan maaf yang sangat manusiawi",
                },
                ExampleSentence {
                    en: "You want to grab street food after our shift? Count me in, I'm down!",
                    phonetic: "yu wont tu greb striit fuud af-ter au-er shift? kaunt mi in, aim daun",
                    id: "Kamu mau cari jajanan kaki lima pulang shift? Aku ikut, gas!",
                    context: "'Count me in' dan 'I'm down' untuk antusiasme tinggi",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membantu Pelanggan Asing di Minimarket Semarang",
                lines: vec![
                    DialogueLine {
                        speaker: "Tourist",
                        en: "Excuse me, hi! Do you happen to sell local prepaid SIM cards or data top-ups here?",
                        id: "Permisi, hai! Apakah di sini kebetulan jual kartu SIM prabayar lokal atau isi ulang kuota data?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Hi there! We don't carry physical SIM cards at this branch, but we do sell data top-up vouchers right here at the counter.",
                        id: "Hai! Kami nggak nyetok kartu SIM fisik di cabang ini, tapi kami jual voucher isi ulang paket data di kasir ini.",
                    },
                    DialogueLine {
                        speaker: "Tourist",
                        en: "Oh, that works! I already have a Telkomsel number; I just ran out of data. How much is a 10GB package?",
                        id: "Oh, itu pas banget! Saya udah punya nomor Telkomsel; cuma baru aja kehabisan kuota. Berapa harga paket 10GB?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Let me check on the system for you... Okay, the 10GB weekly promo is forty-five thousand rupiah.",
                        id: "Biar saya cek di sistem sebentar... Oke, promo mingguan 10GB harganya empat puluh lima ribu rupiah.",
                    },
                    DialogueLine {
                        speaker: "Tourist",
                        en: "Awesome, I'll take that! Can I pay by tapping my card or using QRIS?",
                        id: "Mantap, saya ambil yang itu! Bisa bayar pakai tap kartu atau QRIS?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "QRIS works great! Just type your phone number on this keypad first, and then scan the code right here.",
                        id: "Pakai QRIS bisa banget! Ketik nomor HP Anda di tombol ini dulu, lalu scan kodenya di sebelah sini.",
                    },
                    DialogueLine {
                        speaker: "Tourist",
                        en: "Done! Thank you so much for your help, man. Really appreciate it.",
                        id: "Beres! Makasih banyak bantuannya, bro. Sangat menghargainya.",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "No worries at all! Enjoy your time in Semarang, and have a great day!",
                        id: "Sama-sama, santai aja! Selamat menikmati waktu di Semarang, dan semoga harimu menyenangkan!",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "What do you want to buy? (intonasi datar/langsung)",
                    right: "Hi! Are you looking for anything specific today?",
                    reason: "'What do you want' terdengar terlalu tajam bagi penutur asli; 'Are you looking for anything specific?' jauh lebih ramah.",
                },
                MistakeItem {
                    wrong: "Take away or eat here?",
                    right: "For here or to go?",
                    reason: "Meski 'take away' dipahami di Inggris/Australia, 'For here or to go?' adalah frasa universal paling natural di kasir restoran.",
                },
                MistakeItem {
                    wrong: "Never mind! (saat membalas ucapan terima kasih)",
                    right: "No worries! / You're very welcome! / Anytime!",
                    reason: "'Never mind' artinya 'Lupakan saja / Sudahlah' (nada kecewa/menyerah), BUKAN 'Sama-sama'!",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pelanggan berkata 'Thank you so much for helping me!' — manakah balasan yang SALAH karena maknanya 'Lupakan saja'?",
                    options: vec![
                        "No worries at all!",
                        "Anytime!",
                        "Never mind!",
                        "My pleasure!",
                    ],
                    answer_index: 2,
                    explanation: "'Never mind' berarti 'sudahlah / lupakan saja', sering keliru dipakai sebagai pengganti 'You're welcome'.",
                },
                QuizItem {
                    question: "Jika kamu ingin memesan burger dengan saus disajikan terpisah di wadah kecil, kamu berkata:",
                    options: vec![
                        "Put the sauce on the side, please.",
                        "Separate the sauce from me.",
                        "Give me sauce outside burger.",
                        "Hold the sauce forever.",
                    ],
                    answer_index: 0,
                    explanation: "'On the side' adalah istilah standar restoran untuk saus atau pelengkap yang disajikan terpisah.",
                },
            ],
        },
        Chapter {
            id: 10,
            part: "Bagian III • Bahasa Manusia Nyata, Percakapan & Kefasihan",
            number_label: "Bab 10",
            title: "Phrasal Verbs & Idiom Populer Native Speaker",
            subtitle: "Memahami kombinasi kata kerja yang membuat bahasa Inggris terasa hidup, lengkap dengan aturan pemisahan objek dan idiom modern.",
            level: "Menengah - Mahir",
            read_minutes: 12,
            core_analogy: "Phrasal verb itu seperti reaksi kimia: 'figure' (angka/sosok) dicampur dengan 'out' (keluar) tidak berarti 'angka keluar', melainkan 'menemukan jawaban atau memecahkan masalah'! Penutur asli selalu memilih phrasal verb daripada kata formal Latin karena terasa lebih hangat dan membumi.",
            sections: vec![
                SectionBlock {
                    heading: "1. Mengapa Penutur Asli Lebih Suka Phrasal Verbs?",
                    paragraphs: vec![
                        "Dalam kamus, kata 'postpone' (menunda) dan 'put off' punya arti yang sama. Namun saat mengobrol dengan teman, mengatakan 'Let's postpone our meeting' terdengar seperti pengumuman direktur perusahaan. Manusia biasa akan berkata: 'Let's put off our hangout until Sunday.'",
                        "Memahami 12 phrasal verbs inti berikut akan langsung meningkatkan pemahamanmu saat menonton YouTube, film, maupun membaca komentar internasional:",
                    ],
                    bullets: vec![
                        "Figure out = memecahkan masalah / memahami: 'I finally figured out why the CSS layout was broken.'",
                        "Run out of = kehabisan stok/waktu: 'We ran out of milk, so I need to restock.'",
                        "Look forward to + Verb-ing = sangat menantikan: 'I'm looking forward to trying that new place.'",
                        "Bring up = mengangkat topik pembicaraan: 'Glad you brought that up—we need to discuss it.'",
                        "End up + Verb-ing = akhirnya malah / berujung pada: 'I planned to sleep early, but I ended up coding until 2 AM.'",
                        "Put up with = menoleransi / sabar menghadapi sesuatu yang menyebalkan: 'I can't put up with slow internet anymore.'",
                        "Catch up (with someone) = mengejar ketertinggalan kabar / ngobrol lama nggak ketemu: 'Let's grab coffee and catch up!'",
                        "Back up = mencadangkan data / mendukung seseorang: 'Always back up your code to GitHub.'",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Aturan Pemisahan Objek: 'Turn off the light' vs 'Turn it off'",
                    paragraphs: vec![
                        "Banyak phrasal verb bisa dipisah oleh objek di tengahnya. Jika objeknya berupa kata benda panjang, kamu bebas menaruhnya di tengah atau di belakang. TETAPI jika objeknya sudah disingkat menjadi kata ganti (it, them, him, her), kata ganti itu WAJIB diselipkan di tengah!",
                    ],
                    bullets: vec![
                        "Benda penuh (Bebas): 'Turn off the scanner' ✅ DAN 'Turn the scanner off' ✅.",
                        "Kata ganti 'it / them' (Wajib di tengah): 'Turn it off' ✅ — JANGAN pernah berkata 'Turn off it' ❌!",
                        "Contoh lain: 'Pick me up at 7' ✅ (bukan 'Pick up me') | 'Figure it out' ✅ (bukan 'Figure out it').",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Aturan Pronouns pada Separable Phrasal Verbs",
                            formula: "Verb + Pronoun (it / them / me / you) + Particle (up / off / out / on)",
                            note: "Contoh: Turn it on | Write it down | Back them up | Pick her up.",
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "10 Idiom Manusiawi yang Sering Muncul di Obrolan & YouTube",
                    headers: vec!["Idiom", "Arti Sebenarnya", "Contoh Penggunaan Alami"],
                    rows: vec![
                        vec!["Piece of cake", "Sangat gampang", "Once you get the hang of it, Rust syntax is a piece of cake."],
                        vec!["Get the hang of it", "Mulai terbiasa / paham polanya", "It felt weird at first, but I'm finally getting the hang of it."],
                        vec!["Call it a day", "Menyudahi kerja hari ini", "We've fixed ten bugs—let's call it a day and get dinner."],
                        vec!["Under the weather", "Kurang enak badan / meriang", "I'm feeling a bit under the weather, so I'll rest tonight."],
                        vec!["Break the bank", "Menguras tabungan / terlalu mahal", "You can build a great setup without breaking the bank."],
                        vec!["On the same page", "Sepaham / satu frekuensi", "Let's review the checklist so we're all on the same page."],
                        vec!["Hit the sack / hit the hay", "Pergi tidur", "I have a 6 AM shift tomorrow, so I'm gonna hit the sack."],
                        vec!["Once in a blue moon", "Jarang banget", "I only eat fast food once in a blue moon."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "I planned to just check one error, but I ended up refactoring the whole file!",
                    phonetic: "ai plend tu jast chek wan e-rer, bat ai en-ded ap ri-fek-to-ring dhe houl fail",
                    id: "Tadinya cuma niat ngecek satu error, eh akhirnya malah merombak seluruh isi file-nya!",
                    context: "'End up + Verb-ing' sangat sering dipakai untuk kejadian tak terduga",
                },
                ExampleSentence {
                    en: "If you don't know the meaning of a word, write it down and look it up later.",
                    phonetic: "if yu dount nou dhe mii-ning ov e werd, rait it daun end luk it ap lei-ter",
                    id: "Kalau kamu nggak tahu arti sebuah kata, catat dan cari artinya nanti.",
                    context: "Kata ganti 'it' selalu diselipkan di tengah ('write it down', 'look it up')",
                },
                ExampleSentence {
                    en: "We haven't hung out in ages—let's grab burgers this weekend and catch up!",
                    phonetic: "wi ha-vent hang aut in ei-jiz—lets greb ber-gerz dhis wiik-end end kech ap",
                    id: "Kita udah lama banget nggak nongkrong—ayo makan burger akhir pekan ini sambil ngobrolin kabar terbaru!",
                    context: "'Catch up' = saling bertukar cerita setelah lama tidak bertemu",
                },
                ExampleSentence {
                    en: "I'm pretty beat after today's shift, so I'm going to hit the sack early.",
                    phonetic: "aim pri-ti biit af-ter tu-deiz shift, so aim go-ing tu hit dhe sek er-li",
                    id: "Aku capek banget habis shift hari ini, jadi aku mau tidur lebih awal.",
                    context: "'Beat' (slang: sangat lelah) + 'hit the sack' (pergi tidur)",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Begadang Memperbaiki Bug Lalu Memutuskan Istirahat",
                lines: vec![
                    DialogueLine {
                        speaker: "Kevin",
                        en: "Bro, you're still online? Did you ever figure out why the JSON search wasn't matching bullets?",
                        id: "Bro, kamu masih online? Kamu udah nemu belum kenapa pencarian JSON-nya nggak nyocokin poin materi?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yeah! I finally figured it out ten minutes ago. The loop was only scanning paragraphs and skipping the bullets vector.",
                        id: "Udah! Akhirnya aku nemu solusinya sepuluh menit lalu. Loop-nya tadi cuma nge-scan paragraf dan ngelewatin vektor bullets.",
                    },
                    DialogueLine {
                        speaker: "Kevin",
                        en: "Nice! Glad you didn't give up on it. How's the rest of the app running now?",
                        id: "Mantap! Untung kamu nggak nyerah. Gimana sisa bagian aplikasinya sekarang?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Super smooth! Once I got the hang of Rust's borrowing rules, everything else felt like a piece of cake.",
                        id: "Mulus banget! Begitu aku mulai paham pola aturan borrowing di Rust, sisanya terasa gampang banget.",
                    },
                    DialogueLine {
                        speaker: "Kevin",
                        en: "That's awesome, man. Make sure you back it up, and then let's call it a day—you've got work in the morning!",
                        id: "Keren banget, bro. Pastiin kamu backup dulu, habis itu ayo udahan hari ini—kamu masuk kerja besok pagi!",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Will do! I'm pushing the code now, and then I'm definitely hitting the sack.",
                        id: "Siap! Aku push kodenya sekarang, habis itu aku pasti langsung tidur.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "The music is too loud—please turn down it.",
                    right: "The music is too loud—please turn it down.",
                    reason: "Kata ganti 'it' tidak boleh ditaruh di belakang phrasal verb yang bisa dipisah; wajib di tengah ('turn it down').",
                },
                MistakeItem {
                    wrong: "I look forward to see you next week.",
                    right: "I look forward to seeing you next week.",
                    reason: "Kata 'to' dalam 'look forward to' adalah preposisi, sehingga wajib diikuti Verb-ing ('seeing').",
                },
                MistakeItem {
                    wrong: "We ended up stay at home because of the rain.",
                    right: "We ended up staying at home because of the rain.",
                    reason: "Setelah 'end up', kata kerja berikutnya wajib menggunakan bentuk Verb-ing.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih susunan kalimat yang benar saat menggunakan objek kata ganti 'them':",
                    options: vec![
                        "Don't forget to back up them before updating.",
                        "Don't forget to back them up before updating.",
                        "Don't forget to backing up them before updating.",
                        "Don't forget back up them before updating.",
                    ],
                    answer_index: 1,
                    explanation: "Objek kata ganti ('them') wajib diletakkan di antara kata kerja ('back') dan partikelnya ('up').",
                },
                QuizItem {
                    question: "Apa arti ungkapan 'Let's call it a day'?",
                    options: vec![
                        "Ayo kita menelepon sepanjang hari.",
                        "Ayo kita akhiri pekerjaan/aktivitas hari ini dan beristirahat.",
                        "Hari ini adalah hari yang sangat buruk.",
                        "Ayo kita mulai bekerja dari awal lagi.",
                    ],
                    answer_index: 1,
                    explanation: "'Call it a day' adalah idiom umum yang berarti menyudahi pekerjaan untuk hari ini.",
                },
            ],
        },
        Chapter {
            id: 11,
            part: "Bagian III • Bahasa Manusia Nyata, Percakapan & Kefasihan",
            number_label: "Bab 11",
            title: "Connected Speech, Reductions & Filler Words (Bicara Seperti Native)",
            subtitle: "Membongkar rahasia mengapa penutur asli terdengar sangat cepat dan mengalir—dari 'gonna/wanna' hingga jembatan kata alami.",
            level: "Menengah - Mahir",
            read_minutes: 11,
            core_analogy: "Di buku pelajaran, setiap kata berdiri tegak dengan jarak rapi seperti tentara baris-berbaris: 'What - are - you - going - to - do?'. Dalam mulut manusia sungguhan, kata-kata itu saling melebur dan berpegangan tangan demi menghemat tenaga otot mulut: 'Whatcha gonna do?'.",
            sections: vec![
                SectionBlock {
                    heading: "1. Reductions: Peleburan Kata dalam Obrolan Harian",
                    paragraphs: vec![
                        "Memahami reductions punya dua manfaat besar: pertama, telingamu tidak lagi kaget saat menonton film atau mendengarkan bule berbicara; kedua, ritme bicaramu sendiri terdengar jauh lebih santai dan manusiawi.",
                        "Catatan penting: gunakan bentuk leburan ini saat BERBICARA atau mengirim chat santai ke teman—jangan menulis 'gonna' atau 'wanna' di email lamaran kerja atau laporan resmi!",
                    ],
                    bullets: vec![
                        "Going to → Gonna: 'I'm gonna grab a bite before my shift.' (Aku mau cari makan sebentar sebelum shift.)",
                        "Want to → Wanna: 'Do you wanna test this new feature?' (Kamu mau nyobain fitur baru ini?)",
                        "Got to / Have to → Gotta: 'I gotta run, my shift starts in ten minutes!' (Aku harus cabut nih, shift-ku mulai 10 menit lagi!)",
                        "Kind of / Sort of → Kinda / Sorta: 'It's kinda tricky at first, but you'll get it.' (Agak ribet di awal sih, tapi nanti kamu paham.)",
                        "Let me → Lemme | Give me → Gimme: 'Lemme check the receipt' / 'Gimme a second!'",
                        "Don't know → Dunno: 'I dunno, maybe we should ask the supervisor.'",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Linking Sounds: Jembatan Antar-Kata",
                    paragraphs: vec![
                        "Penutur asli tidak berhenti mengambil napas di setiap spasi antar-kata. Ketika sebuah kata berakhiran huruf konsonan dan kata berikutnya berawalan huruf vokal, keduanya langsung disambung menjadi satu bunyi:",
                    ],
                    bullets: vec![
                        "Pick it up → terdengar seperti 'pi-ki-tup' (bukan 'pick - it - up' terputus).",
                        "Check it out → terdengar seperti 'che-ki-taut' (Coba lihat deh!).",
                        "Not at all → terdengar seperti 'no-da-tol' (Sama sekali tidak).",
                        "Did you → sering melebur menjadi 'didja': 'Didja eat yet?' (Udah makan belum?).",
                        "What are you → sering melebur menjadi 'whatcha': 'Whatcha working on?' (Lagi ngerjain apa?).",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "3. Filler Words yang Elegan (Biar Nggak Cuma 'Eee...' Saat Mikir)",
                    paragraphs: vec![
                        "Saat otakmu sedang mencari kosakata bahasa Inggris di tengah obrolan, jangan terdiam mematung atau menggumam panjang. Penutur asli juga butuh waktu berpikir—mereka mengisinya dengan jembatan kata alami:",
                    ],
                    bullets: vec![
                        "'You know...' → Tahu kan / gimana ya... ('It's a small room, you know, just enough for a bed and a desk.')",
                        "'I mean...' → Maksudku... (dipakai untuk memperjelas atau mengoreksi ucapan sendiri).",
                        "'Honestly...' / 'To be honest...' → Jujur aja ya... (memberi kesan tulus dan terbuka).",
                        "'Basically...' → Intinya sih / pada dasarnya... (memulai ringkasan sederhana).",
                        "'Let me think...' / 'Let's see...' → Bentar, aku mikir dulu / coba lihat ya...",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Dari Tulisan Buku ke Ucapan Mulut Manusia",
                    headers: vec!["Tulisan Baku", "Ucapan Alami (Spoken)", "Pelafalan Praktis", "Contoh Kalimat"],
                    rows: vec![
                        vec!["going to", "gonna", "go-na", "I'm gonna deploy the app tonight."],
                        vec!["want to", "wanna", "wo-na", "Do you wanna split a large pizza?"],
                        vec!["have got to", "gotta", "ga-ta", "I gotta clock in before 6 AM."],
                        vec!["kind of", "kinda", "kain-da", "This UI looks kinda clean, right?"],
                        vec!["let me", "lemme", "le-mi", "Lemme show you how it works."],
                        vec!["what are you", "whatcha", "wo-cha", "Whatcha up to this weekend?"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Gimme a second, lemme check if the server is already running on localhost.",
                    phonetic: "gi-mi e se-kend, le-mi chek if dhe ser-ver iz ol-re-di ra-ning on lou-kel-houst",
                    id: "Kasih aku sedetik, biar aku cek apakah server-nya udah jalan di localhost.",
                    context: "Kombinasi 'gimme' dan 'lemme' dalam obrolan kolaborasi teknis yang santai",
                },
                ExampleSentence {
                    en: "Honestly, I'm kinda tired today, so I'm just gonna order food and chill.",
                    phonetic: "o-nest-li, aim kain-da tai-erd tu-dei, so aim jast go-na or-der fuud end chil",
                    id: "Jujur, aku agak capek hari ini, jadi aku cuma mau pesan makan dan santai aja.",
                    context: "Aliran kalimat santai dengan 'Honestly', 'kinda', dan 'gonna'",
                },
                ExampleSentence {
                    en: "Hey, check it out! I added offline audio pronunciation to every single example.",
                    phonetic: "hei, che-ki-taut! ai e-ded of-lain o-di-o pro-nan-si-ei-shon tu ev-ri sing-gel ig-zam-pel",
                    id: "Hei, coba lihat nih! Aku nambahin pelafalan audio offline ke setiap contoh kalimat.",
                    context: "'Check it out' menyambung menjadi 'che-ki-taut'",
                },
                ExampleSentence {
                    en: "I mean, it's not a huge budget, you know, so every rupiah counts.",
                    phonetic: "ai miin, its not e hyuuj ba-jet, yu nou, so ev-ri ru-pi-ya kaunts",
                    id: "Maksudku, anggarannya memang nggak gede banget, tahu kan, jadi setiap rupiah itu berharga.",
                    context: "Memakai 'I mean' dan 'you know' sebagai jeda berpikir yang natural",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Obrolan Cepat Sebelum Masuk Shift Kerja",
                lines: vec![
                    DialogueLine {
                        speaker: "Raka",
                        en: "Yo Haikal! Whatcha up to? Didja get a chance to eat before coming in?",
                        id: "Yo Haikal! Lagi ngapain? Sempat makan nggak sebelum masuk?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yeah, I grabbed some fried rice on the way here. Honestly, I'm kinda sleepy though—stayed up coding again.",
                        id: "Iya, aku sempat beli nasi goreng di jalan ke sini. Jujur, agak ngantuk sih—begadang ngoding lagi.",
                    },
                    DialogueLine {
                        speaker: "Raka",
                        en: "Haha, I dunno how you do it, man! Lemme guess—working on that English book app?",
                        id: "Haha, aku nggak ngerti gimana kamu kuat, bro! Coba kutebak—ngerjain aplikasi buku bahasa Inggris itu?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Spot on! I'm gonna test the new search endpoint during my break. Check it out later if you have a minute.",
                        id: "Tepat sasaran! Aku bakal ngetes endpoint pencarian barunya pas jam istirahat. Nanti lihat-lihat ya kalau ada waktu semenit.",
                    },
                    DialogueLine {
                        speaker: "Raka",
                        en: "For sure! Oh, look at the clock—we gotta head to the front counter now.",
                        id: "Pasti! Oh, lihat jam tuh—kita harus ke meja kasir depan sekarang.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I'm gonna to buy a new charger.",
                    right: "I'm gonna buy a new charger.",
                    reason: "'Gonna' sudah merupakan singkatan dari 'going to', jadi jangan menambahkan 'to' lagi setelahnya!",
                },
                MistakeItem {
                    wrong: "Dear Hiring Manager, I wanna apply for this position. (di email resmi)",
                    right: "Dear Hiring Manager, I would like to apply for this position.",
                    reason: "'Wanna' dan 'gonna' hanya untuk percakapan lisan atau chat santai, bukan tulisan profesional/resmi.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Manakah penggunaan 'gonna' yang benar secara struktur lisan?",
                    options: vec![
                        "She is gonna to call you later.",
                        "She's gonna call you later.",
                        "She gonna calls you later.",
                        "She going gonna call you later.",
                    ],
                    answer_index: 1,
                    explanation: "'Gonna' menggantikan 'going to', sehingga tetap membutuhkan 'is' ('She's') dan langsung diikuti Verb 1 ('call').",
                },
                QuizItem {
                    question: "Jika kamu membutuhkan waktu sebentar untuk berpikir di tengah kalimat, ungkapan mana yang paling alami?",
                    options: vec![
                        "Please wait my brain is loading.",
                        "I mean, let me think for a second...",
                        "Stop talking I want think.",
                        "Eeeeee... nothing.",
                    ],
                    answer_index: 1,
                    explanation: "'I mean, let me think for a second...' adalah jembatan berpikir yang sopan dan sangat natural.",
                },
            ],
        },
        Chapter {
            id: 12,
            part: "Bagian III • Bahasa Manusia Nyata, Percakapan & Kefasihan",
            number_label: "Bab 12",
            title: "Reading Comprehension: Kisah Nyata, Mindset & Budaya Kerja",
            subtitle: "Melatih daya tangkap membaca teks panjang melalui dua bacaan utuh yang relevan dengan kehidupan nyata, lengkap dengan terjemahan dan analisis kosakata.",
            level: "Menengah - Mahir",
            read_minutes: 14,
            core_analogy: "Membaca teks panjang dalam bahasa Inggris itu seperti melihat lukisan besar: jangan menempelkan hidungmu satu sentimeter dari kanvas untuk mengeja tiap titik kuas (kata asing). Mundur selangkah, tangkap dulu alur cerita satu paragraf utuh, baru perhatikan detail kosakatanya.",
            sections: vec![
                SectionBlock {
                    heading: "Bacaan 1 • Building Big Dreams from a Small Boarding Room",
                    paragraphs: vec![
                        "Every afternoon, right after wrapping up his morning retail shift in West Semarang, nineteen-year-old Haikal heads back to his small boarding room, brews a hot cup of tea, and opens his Android smartphone. While most people view a phone purely as a device for scrolling social media or watching short videos, he turns his pocket-sized screen into a portable software workshop using Termux.",
                        "At first, writing Python scripts and compiling Rust web servers on a touch screen felt frustrating. A single misplaced semicolon or borrowing conflict could trigger walls of confusing compiler errors. However, instead of throwing in the towel, he learned to read error messages patiently, break big features into tiny testable pieces, and celebrate every small win along the way.",
                        "Within just a few months, those quiet late-night sessions evolved into real, working applications—from offline expense trackers to interactive digital books deployed cleanly on the cloud. His journey is a vivid reminder that discipline and curiosity matter far more than owning expensive gear.",
                    ],
                    bullets: vec![
                        "Wrapping up = menyelesaikan / membereskan bagian akhir.",
                        "Pocket-sized screen = layar seukuran saku.",
                        "Throwing in the towel (idiom) = menyerah (berasal dari istilah tinju saat pelatih melempar handuk ke ring).",
                        "Vivid reminder = pengingat yang nyata dan kuat.",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "Terjemahan Alami Bacaan 1",
                    paragraphs: vec![
                        "Setiap sore, tepat setelah menyelesaikan shift ritel paginya di Semarang Barat, Haikal yang berusia sembilan belas tahun kembali ke kamar kosnya yang mungil, menyeduh secangkir teh hangat, dan membuka ponsel pintar Android-nya. Sementara kebanyakan orang memandang ponsel semata-mata sebagai alat untuk menggulir media sosial atau menonton video pendek, ia mengubah layar seukuran sakunya menjadi bengkel perangkat lunak portabel menggunakan Termux.",
                        "Pada awalnya, menulis skrip Python dan mengompilasi server web Rust di layar sentuh terasa bikin frustrasi. Satu titik koma yang salah tempat atau konflik borrowing bisa memicu deretan pesan error kompiler yang membingungkan. Namun, alih-alih menyerah begitu saja, ia belajar membaca pesan error dengan sabar, memecah fitur besar menjadi bagian-bagian kecil yang mudah diuji, dan merayakan setiap kemenangan kecil di sepanjang prosesnya.",
                        "Hanya dalam beberapa bulan, sesi-sesi malam yang tenang itu berkembang menjadi aplikasi nyata yang berfungsi—mulai dari pencatat pengeluaran offline hingga buku digital interaktif yang di-deploy dengan rapi ke cloud. Perjalanannya menjadi pengingat nyata bahwa disiplin dan rasa ingin tahu jauh lebih penting daripada memiliki peralatan mahal.",
                    ],
                    bullets: vec![],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "Bacaan 2 • The Psychology of Small Habits & Financial Compounding",
                    paragraphs: vec![
                        "Human beings often overestimate what they can accomplish in a single weekend, yet dramatically underestimate what small daily habits can build over five years. Whether you are learning a new language, debugging complex code, or setting aside a small portion of your paycheck for long-term investments, the secret ingredient is compounding.",
                        "In the beginning, progress feels almost invisible. Saving a modest amount every month or memorizing five natural English expressions a day does not create overnight fireworks. Yet if you stay the course without interrupting the chain, those tiny efforts eventually snowball into momentum that no one can take away from you.",
                    ],
                    bullets: vec![
                        "Overestimate vs Underestimate = menilai terlalu tinggi vs meremehkan / menilai terlalu rendah.",
                        "Overnight fireworks = hasil spektakuler dalam semalam.",
                        "Stay the course (idiom) = tetap bertahan di jalur sampai tujuan tercapai.",
                        "Snowball into momentum = menggelinding membesar seperti bola salju menjadi momentum kuat.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Kosakata & Idiom Kunci dari Kedua Bacaan",
                    headers: vec!["Kata / Frasa", "Jenis", "Arti Kontekstual"],
                    rows: vec![
                        vec!["head back", "Phrasal Verb", "kembali / pulang menuju tempat asal"],
                        vec!["throw in the towel", "Idiom", "menyerah kalah"],
                        vec!["evolve into", "Verb + Prep", "berkembang / berubah wujud menjadi"],
                        vec!["set aside", "Phrasal Verb", "menyisihkan (uang atau waktu)"],
                        vec!["stay the course", "Idiom", "konsisten bertahan menjalani proses"],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Whenever a bug looks overwhelming, break it down into tiny testable pieces.",
                    phonetic: "we-ne-ver e bag luks ou-ver-wel-ming, breik it daun in-tu tai-ni tes-ta-bel pii-siz",
                    id: "Setiap kali sebuah bug terlihat bikin kewalahan, pecah saja menjadi bagian-bagian kecil yang bisa dites.",
                    context: "'Overwhelming' = terasa terlalu berat / bikin kewalahan",
                },
                ExampleSentence {
                    en: "People often underestimate how much progress they can make in just 15 minutes a day.",
                    phonetic: "pii-pel o-fen an-der-es-ti-meit hau mach pro-gres dhei ken meik in jast fif-tiin mi-nits e dei",
                    id: "Orang-orang sering meremehkan seberapa banyak kemajuan yang bisa mereka buat cuma dalam 15 menit sehari.",
                    context: "Kosakata dari Bacaan 2 tentang efek kumulatif kebiasaan kecil",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Diskusi Reflektif Tentang Isi Bacaan",
                lines: vec![
                    DialogueLine {
                        speaker: "Mentor",
                        en: "After reading both passages, what stood out to you the most?",
                        id: "Setelah membaca kedua bacaan tadi, hal apa yang paling berkesan buatmu?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "I really liked the part about compounding—how tiny daily actions look invisible at first, then snowball later on.",
                        id: "Aku suka banget bagian tentang compounding—gimana tindakan kecil harian kelihatan nggak berdampak di awal, lalu membesar belakangan.",
                    },
                    DialogueLine {
                        speaker: "Mentor",
                        en: "Exactly! And notice how both stories connect: whether it's coding on a phone, saving money, or speaking English, consistency beats intensity.",
                        id: "Tepat sekali! Dan perhatikan gimana kedua cerita itu nyambung: entah itu ngoding di HP, nabung, atau ngomong bahasa Inggris, konsistensi mengalahkan intensitas sesaat.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Instead of throw in the towel, he kept trying.",
                    right: "Instead of throwing in the towel, he kept trying.",
                    reason: "Setelah preposisi 'instead of', kata kerja wajib berbentuk Verb-ing ('throwing').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Apa arti idiom 'throw in the towel' berdasarkan konteks Bacaan 1?",
                    options: vec![
                        "Membersihkan layar ponsel dengan handuk.",
                        "Menyerah saat menghadapi kesulitan.",
                        "Beristirahat sejenak setelah mandi.",
                        "Membeli peralatan kerja yang baru.",
                    ],
                    answer_index: 1,
                    explanation: "'Throw in the towel' adalah idiom populer yang berarti menyerah.",
                },
                QuizItem {
                    question: "Menurut Bacaan 2, mengapa orang sering gagal membangun kebiasaan baru?",
                    options: vec![
                        "Karena mereka mengharapkan hasil instan dalam semalam dan meremehkan dampak langkah kecil jangka panjang.",
                        "Karena belajar 15 menit sehari terlalu lama.",
                        "Karena compounding hanya berlaku untuk uang.",
                        "Karena mereka tidak punya ponsel mahal.",
                    ],
                    answer_index: 0,
                    explanation: "Bacaan 2 menjelaskan bahwa langkah kecil tidak menciptakan 'overnight fireworks', sehingga orang sering berhenti sebelum efek bola saljunya terasa.",
                },
            ],
        },
        Chapter {
            id: 13,
            part: "Bagian IV • Tingkat Lanjut: Nuansa Emosi, Logika & Kalimat Dewasa",
            number_label: "Bab 13",
            title: "Passive Voice & Causative (Have / Get Something Done)",
            subtitle: "Cara mengalihkan fokus pembicaraan saat pelaku tidak penting, serta ungkapan wajib saat meminta orang lain mengerjakan sesuatu untuk kita.",
            level: "Menengah - Mahir",
            read_minutes: 11,
            core_analogy: "Kalimat aktif menyorot SIAPA pelakunya ('Mekanik memperbaiki motor saya'). Kalimat pasif memutar lampu sorot ke HASIL atau KORBANNYA ('Motor saya sudah diperbaiki!'). Sementara Causative dipakai saat kamu menyuruh atau membayar orang lain melakukan jasa untukmu ('I got my phone screen fixed').",
            sections: vec![
                SectionBlock {
                    heading: "1. Kapan Manusia Memakai Kalimat Pasif (Passive Voice)?",
                    paragraphs: vec![
                        "Dalam kehidupan nyata, sering kali kita tidak tahu siapa pelakunya, atau pelakunya memang tidak penting untuk disebut. Misalnya saat barangmu hilang, fitur aplikasi sudah dirilis, atau jalan sedang ditutup:",
                    ],
                    bullets: vec![
                        "Rumus Inti Pasif: To Be (am/is/are/was/were/been) + Verb 3.",
                        "Masa Kini: 'All transactions are recorded automatically in the database.' (Semua transaksi tercatat otomatis di database.)",
                        "Masa Lampau: 'My package was delivered this morning.' (Paketku sudah diantar tadi pagi.)",
                        "Sudah Selesai (Present Perfect Passive): 'The new update has just been deployed!' (Pembaruan barunya baru saja di-deploy!)",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Formula Passive Voice",
                            formula: "Objek/Fokus + To Be (sesuai waktu) + Verb 3 (+ by pelaku jika perlu)",
                            note: "Contoh: This app was built using Rust. (Aplikasi ini dibangun menggunakan Rust.)",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Causative (Get / Have Something Done): Jasa & Perbaikan",
                    paragraphs: vec![
                        "Hati-hati dengan kalimat jebakan ini: jika kamu berkata 'I cut my hair yesterday', penutur asli akan membayangkan kamu memegang gunting di depan cermin dan memotong rambutmu sendiri! Kalau kamu pergi ke barbershop, manusia berbahasa Inggris berkata: 'I got my hair cut yesterday.'",
                        "Pola 'get / have + benda + Verb 3' ini super berguna untuk urusan servis HP, potong rambut, cuci motor, hingga memperbaiki sesuatu:",
                    ],
                    bullets: vec![
                        "Servis HP: 'I need to get my charging port fixed.' (Aku perlu ngebenerin port cas HP-ku ke tukang servis.)",
                        "Potong rambut: 'Where do you usually get your hair cut?' (Kamu biasanya potong rambut di mana?)",
                        "Kejadian tidak diinginkan: 'He got his wallet stolen on the bus.' (Dompetnya kecopetan di bus.)",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Formula Causative (Menyuruh/Memakai Jasa Orang Lain)",
                            formula: "Subject + get / have + Benda + Verb 3",
                            note: "Contoh: I'm going to get my motorbike serviced this weekend.",
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Perbandingan Kalimat Aktif, Pasif & Causative",
                    headers: vec!["Jenis Kalimat", "Contoh Kalimat", "Fokus Makna"],
                    rows: vec![
                        vec!["Aktif", "I fixed the CSS bug myself.", "Saya sendiri yang mengerjakannya."],
                        vec!["Pasif", "The CSS bug was fixed last night.", "Fokus pada bug yang sudah beres."],
                        vec!["Causative", "I got my phone screen replaced at the shop.", "Teknisi toko yang menggantinya untuk saya."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "All promo sales recaps are verified before the evening shift takes over.",
                    phonetic: "ol pro-mo seilz ri-keps ar ve-ri-faid bi-for dhi iiv-ning shift teiks ou-ver",
                    id: "Semua rekap penjualan promo diverifikasi sebelum shift malam mengambil alih.",
                    context: "Passive voice di lingkungan kerja operasional",
                },
                ExampleSentence {
                    en: "I finally got my cracked screen protector replaced at the mall.",
                    phonetic: "ai fai-na-li got mai krekt skriin pro-tek-ter ri-pleist et dhe mol",
                    id: "Akhirnya aku ganti anti-goresku yang retak di mal.",
                    context: "Memakai 'got + benda + Verb 3' karena dipasangkan oleh penjual",
                },
                ExampleSentence {
                    en: "This entire interactive book API was written in pure Rust for maximum speed.",
                    phonetic: "dhis en-tai-er in-ter-ek-tiv buk ei-pi-ai woz ri-ten in pyur rast for mek-si-mam spiid",
                    id: "Seluruh API buku interaktif ini ditulis dalam Rust murni demi kecepatan maksimal.",
                    context: "Simple Past Passive ('was written')",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Membahas Servis HP & Fitur Baru Aplikasi",
                lines: vec![
                    DialogueLine {
                        speaker: "Dina",
                        en: "Hey, didn't your phone speaker sound muffled last week? It sounds crystal clear now!",
                        id: "Hei, bukannya speaker HP-mu suaranya mendem minggu lalu? Sekarang jernih banget!",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yeah! I got it cleaned at a repair shop near Kalibanteng yesterday. Turns out it was just packed with dust.",
                        id: "Iya! Kemarin aku bersihin di tempat servis dekat Kalibanteng. Ternyata cuma penuh sama debu.",
                    },
                    DialogueLine {
                        speaker: "Dina",
                        en: "Good thing nothing needed to be replaced! How much did that cost?",
                        id: "Untung nggak ada komponen yang perlu diganti! Habis berapa tuh?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Only thirty thousand rupiah, and it was done in fifteen minutes.",
                        id: "Cuma tiga puluh ribu rupiah, dan kelar dalam lima belas menit.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "The package was deliver this morning.",
                    right: "The package was delivered this morning.",
                    reason: "Dalam kalimat pasif, setelah 'was/were' wajib memakai Verb 3 ('delivered'), bukan Verb 1.",
                },
                MistakeItem {
                    wrong: "I need to get my laptop fix tomorrow.",
                    right: "I need to get my laptop fixed tomorrow.",
                    reason: "Setelah 'get + benda', kata kerjanya harus berbentuk Verb 3 ('fixed').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Jika kamu membawa motormu ke bengkel untuk ganti oli, kalimat mana yang paling tepat?",
                    options: vec![
                        "I changed my motorbike oil at the mechanic.",
                        "I got my motorbike oil changed at the repair shop.",
                        "My motorbike oil was change by mechanic.",
                        "I get change my motorbike oil.",
                    ],
                    answer_index: 1,
                    explanation: "'I got my motorbike oil changed' menunjukkan bahwa mekanik bengkel yang mengerjakannya untukmu.",
                },
            ],
        },
        Chapter {
            id: 14,
            part: "Bagian IV • Tingkat Lanjut: Nuansa Emosi, Logika & Kalimat Dewasa",
            number_label: "Bab 14",
            title: "Relative Clauses & Noun Clauses (Menyisipkan Detail Secara Elegan)",
            subtitle: "Cara menjelaskan orang, benda, dan tempat di tengah kalimat tanpa memutus alur bicara, serta memulai kalimat dengan 'What I mean is...'.",
            level: "Menengah - Mahir",
            read_minutes: 12,
            core_analogy: "Relative Clauses (who, which, that, where, whose) itu seperti catatan kaki yang langsung disisipkan mulus di tengah obrolan. Daripada bilang 'Aku ketemu teman. Dia kerja di bank. Dia ngasih saran saham', manusia menyatukannya menjadi: 'I met a friend who works at a bank and gave me stock tips.'",
            sections: vec![
                SectionBlock {
                    heading: "1. Lima Kata Penyisip Detail (Relative Pronouns)",
                    paragraphs: vec![
                        "Gunakan kata-kata berikut untuk langsung menempelkan keterangan tambahan tepat di belakang kata benda yang kamu maksud:",
                    ],
                    bullets: vec![
                        "Who / That (untuk ORANG): 'The cashier who helped us earlier was super friendly.'",
                        "Which / That (untuk BENDA, APLIKASI, IDE): 'The app that I deployed last night loads in under 50 milliseconds.'",
                        "Where (untuk TEMPAT): 'That's the burger joint where we ate last Friday.'",
                        "Whose (untuk KEPEMILIKAN): 'I know a developer whose apps run entirely on Android.'",
                        "Trik Penutur Asli (Menghilangkan 'that/who'): Jika setelah kata penyisip langsung diikuti subjek baru, penutur asli sering menghapusnya agar lebih ringkas! 'The book [that] I'm reading is awesome' → 'The book I'm reading is awesome.'",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Noun Clauses: Kalimat yang Berfungsi Seperti Satu Kata Benda",
                    paragraphs: vec![
                        "Pernah dengar penutur asli memulai kalimat dengan 'What I love about this city is...' atau 'I don't know whether...'? Itulah Noun Clause—cara paling elegan untuk mengungkapkan pendapat, ketidaktahuan, atau penekanan tanpa terdengar kaku:",
                    ],
                    bullets: vec![
                        "'What I like most is...' (Hal yang paling aku suka adalah...): 'What I like most about Rust is its speed and safety.'",
                        "'I'm not sure if / whether...' (Aku kurang yakin apakah...): 'I'm not sure whether the store is open on holidays.'",
                        "'The reason why...' (Alasan mengapa...): 'The reason why I save every month is to build an emergency fund.'",
                        "Perhatikan urutan katanya! Di dalam Noun Clause, JANGAN membalik kata tanya: 'I don't know where is he' ❌ → 'I don't know where he is' ✅.",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Aturan Emas Noun Clause (Bukan Pertanyaan Langsung)",
                            formula: "Frasa Pembuka + Kata Tanya (what/where/why/how) + Subject + Verb",
                            note: "Benar: Can you tell me what time it is? | Salah: Can you tell me what time is it?",
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Panduan Memilih Kata Penyisip Detail",
                    headers: vec!["Kata Penyisip", "Merujuk Pada", "Contoh Kalimat Alami"],
                    rows: vec![
                        vec!["who / that", "Manusia / Orang", "People who practice daily improve much faster."],
                        vec!["which / that", "Benda / Konsep / Kode", "Here's the JSON file that contains all 16 chapters."],
                        vec!["where", "Lokasi / Tempat", "Semarang is the city where I currently live and work."],
                        vec!["whose", "Kepemilikan", "He's the guy whose motorbike is parked outside."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "What I really appreciate about this team is how everyone helps each other out.",
                    phonetic: "wat ai ri-li e-pri-shi-eit e-baut dhis tiim iz hau ev-ri-wan helps iich a-dher aut",
                    id: "Hal yang paling aku hargai dari tim ini adalah gimana semua orang saling bantu satu sama lain.",
                    context: "Memakai 'What I really appreciate... is...' untuk pujian yang dewasa",
                },
                ExampleSentence {
                    en: "The burger place we tried last night has the best melted cheese I've ever had.",
                    phonetic: "dhe ber-ger pleis wi traid last nait hez dhe best mel-ted chiiz aiv e-ver hed",
                    id: "Tempat burger yang kita coba tadi malam punya keju lumer terenak yang pernah aku makan.",
                    context: "Menghilangkan 'that' ('The burger place [that] we tried') agar terdengar seperti penutur asli",
                },
                ExampleSentence {
                    en: "Do you happen to know what time the last bus leaves?",
                    phonetic: "du yu ha-pen tu nou wat taim dhe last bas liivz",
                    id: "Kamu kebetulan tahu nggak jam berapa bus terakhir berangkat?",
                    context: "Susunan Noun Clause ('what time the last bus leaves', bukan 'does the last bus leave')",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Merekomendasikan Tempat Makan & Berbagi Pendapat",
                lines: vec![
                    DialogueLine {
                        speaker: "Rizal",
                        en: "Hey, what's the name of that coffee shop where you usually go to read?",
                        id: "Hei, apa nama kedai kopi tempat kamu biasanya pergi baca buku itu?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Oh, it's called Kopi Senja. What I love about that place is that it stays quiet even on weekends.",
                        id: "Oh, namanya Kopi Senja. Hal yang paling aku suka dari tempat itu adalah suasananya tetap tenang bahkan pas akhir pekan.",
                    },
                    DialogueLine {
                        speaker: "Rizal",
                        en: "Nice! Is that the spot that has free high-speed Wi-Fi and plenty of power outlets?",
                        id: "Mantap! Itu tempat yang punya Wi-Fi gratis kencang dan banyak colokan listrik bukan?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yep, that's the one! Plus, the barista who works the evening shift makes an amazing iced latte.",
                        id: "Yap, itu dia tempatnya! Ditambah lagi, barista yang jaga shift sore bikin es latte yang enak banget.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "I don't know where does he live.",
                    right: "I don't know where he lives.",
                    reason: "Karena diawali 'I don't know', bagian belakangnya bukan pertanyaan langsung—jangan memakai 'does'.",
                },
                MistakeItem {
                    wrong: "The girl which helped me was very kind.",
                    right: "The girl who helped me was very kind. / The girl that helped me...",
                    reason: "Untuk manusia, gunakan 'who' atau 'that'—jangan memakai 'which'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Pilih kalimat yang benar saat menyisipkan pertanyaan di dalam kalimat sopan:",
                    options: vec![
                        "Could you tell me where is the nearest ATM?",
                        "Could you tell me where the nearest ATM is?",
                        "Could you tell me where does the nearest ATM?",
                        "Could you tell me is where the nearest ATM?",
                    ],
                    answer_index: 1,
                    explanation: "Setelah pembuka sopan 'Could you tell me', posisi kata kerja 'is' diletakkan di belakang subjek ('the nearest ATM is').",
                },
            ],
        },
        Chapter {
            id: 15,
            part: "Bagian IV • Tingkat Lanjut: Nuansa Emosi, Logika & Kalimat Dewasa",
            number_label: "Bab 15",
            title: "Berandai-andai, Penyesalan & Nuansa Emosi (If Type 2 & 3, Wish)",
            subtitle: "Mengekspresikan mimpi yang belum terwujud, penyesalan masa lalu ('seharusnya tadi aku...'), dan preferensi pribadi dengan bahasa yang penuh perasaan.",
            level: "Mahir",
            read_minutes: 12,
            core_analogy: "Dalam bahasa Inggris, semakin jauh sebuah khayalan dari kenyataan saat ini, semakin mundur pula bentuk waktu (tense) kata kerjanya! Mengkhayal tentang hari ini memakai Past Tense ('If I had a million dollars...'), sedangkan berandai-andai mengubah masa lalu memakai Past Perfect ('If I had known earlier...').",
            sections: vec![
                SectionBlock {
                    heading: "1. Berkhayal Tentang Sekarang (Second Conditional & Wish)",
                    paragraphs: vec![
                        "Saat kamu ingin membayangkan skenario yang bertentangan dengan kenyataan hari ini—misalnya 'Kalau aku punya waktu 48 jam sehari...' atau 'Andai aku tinggal di dekat pantai...'—gunakan rumus mundur satu langkah ke masa lampau:",
                    ],
                    bullets: vec![
                        "If + Simple Past, Subject + would / could + Verb 1: 'If I had a high-end PC, I would render 3D games in seconds.' (Kenyataannya sekarang belum punya, jadi pakai 'had' dan 'would').",
                        "Khusus To Be dalam khayalan: Gunakan 'were' untuk semua subjek ('If I were you, I would take that offer' — Kalau aku jadi kamu, aku bakal ambil tawaran itu).",
                        "Mengungkapkan harapan dengan 'I wish': 'I wish I spoke English effortlessly!' (Andai aku bisa bicara bahasa Inggris tanpa mikir keras!).",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Khayalan / Pengandaian Tidak Nyata Sekarang (Type 2)",
                            formula: "If + Subject + Verb 2 / were, Subject + would / could + Verb 1",
                            note: "Contoh: If I were you, I'd back up the database right now.",
                        },
                    ],
                },
                SectionBlock {
                    heading: "2. Penyesalan & Evaluasi Masa Lalu (Should Have / Could Have / If Type 3)",
                    paragraphs: vec![
                        "Semua manusia pernah melakukan kesalahan lalu berkata dalam hati: 'Duh, harusnya tadi aku nggak begini...' atau 'Coba aja tadi aku ngecek ulang...'. Tiga ungkapan ini adalah cara paling manusiawi untuk mengekspresikan penyesalan atau kesempatan yang terlewat:",
                    ],
                    bullets: vec![
                        "Should have + Verb 3 (Seharusnya tadi... tapi kenyataannya tidak): 'I should have saved my code before closing Termux!' (Harusnya tadi aku simpan kodenya sebelum nutup Termux!).",
                        "Shouldn't have + Verb 3 (Seharusnya tadi tidak...): 'I shouldn't have drunk coffee at midnight.' (Harusnya tadi aku nggak minum kopi tengah malam.)",
                        "Could have + Verb 3 (Sebenarnya tadi bisa saja...): 'We could have finished early if the Wi-Fi hadn't dropped.'",
                        "If + had + Verb 3, Subject + would have + Verb 3 (Type 3): 'If I had known you were coming, I would have bought extra burgers!'",
                    ],
                    formulas: vec![
                        FormulaBox {
                            label: "Formula Penyesalan Masa Lalu",
                            formula: "Subject + should have (should've) + Verb 3",
                            note: "Dalam percakapan cepat, 'should have' diucapkan seperti 'shoulda' (shu-da).",
                        },
                    ],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "Tiga Tingkat Pengandaian Manusia",
                    headers: vec!["Tipe", "Situasi Nyata", "Contoh Kalimat"],
                    rows: vec![
                        vec!["Type 1 (Peluang Nyata)", "Sangat mungkin terjadi", "If I finish early tonight, I'll watch a movie."],
                        vec!["Type 2 (Khayalan Kini)", "Bertentangan dengan sekarang", "If I lived in Japan, I would eat ramen every week."],
                        vec!["Type 3 (Masa Lalu)", "Sudah lewat, tak bisa diubah", "If I had woken up on time, I wouldn't have missed the bus."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "If I were you, I'd definitely start investing a little bit every month while you're still young.",
                    phonetic: "if ai wer yu, aid de-fi-nit-li start in-ves-ting e li-tel bit ev-ri manth wail yor stil yang",
                    id: "Kalau aku jadi kamu, aku pasti mulai investasi sedikit demi sedikit tiap bulan selagi masih muda.",
                    context: "'If I were you, I'd...' adalah cara terbaik memberi saran empatik",
                },
                ExampleSentence {
                    en: "Oh man, I totally forgot to charge my phone—I should have plugged it in before sleeping!",
                    phonetic: "ou men, ai tou-ta-li for-got tu charj mai foun—ai shud hav plagd it in bi-for slii-ping",
                    id: "Aduh bro, aku lupa banget ngecas HP—harusnya tadi aku colokin sebelum tidur!",
                    context: "'Should have + Verb 3' untuk penyesalan sehari-hari yang sangat natural",
                },
                ExampleSentence {
                    en: "I wish there were more hours in a day so I could work, code, and still get eight hours of sleep.",
                    phonetic: "ai wish dher wer mor au-erz in e dei so ai kud werk, koud, end stil get eit au-erz ov sliip",
                    id: "Andai ada lebih banyak jam dalam sehari supaya aku bisa kerja, ngoding, dan tetap tidur delapan jam.",
                    context: "Memakai 'I wish there were...' untuk harapan yang mustahil",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Curhat Soal File yang Lupa Disimpan & Saran Teman",
                lines: vec![
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Ugh, I can't believe it! My terminal crashed and I lost twenty minutes of edits.",
                        id: "Duh, nggak nyangka banget! Terminal-ku crash dan aku kehilangan editan dua puluh menit.",
                    },
                    DialogueLine {
                        speaker: "Kevin",
                        en: "Ouch, that hurts! Did you have auto-save turned on?",
                        id: "Aduh, nyesek banget! Kamu nyalain auto-save nggak?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "No, I didn't! I definitely should have saved the file manually after every section.",
                        id: "Nggak kunyalain! Aku beneran harusnya nyimpan file-nya secara manual tiap kelar satu bagian.",
                    },
                    DialogueLine {
                        speaker: "Kevin",
                        en: "If I were you, I'd set up a quick Git commit alias right now so it never happens again.",
                        id: "Kalau aku jadi kamu, aku bakal bikin alias Git commit cepat sekarang juga biar nggak kejadian lagi.",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Yeah, good call. If I had set that up earlier, I wouldn't have had to rewrite this whole chapter!",
                        id: "Iya, saran bagus. Coba aja tadi aku udah ngatur itu dari awal, aku nggak perlu nulis ulang seluruh bab ini!",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "If I will have a lot of money, I will buy a house.",
                    right: "If I had a lot of money, I would buy a house.",
                    reason: "Untuk khayalan yang belum terjadi sekarang, gunakan Past Tense ('had') di bagian 'If' dan 'would' di bagian hasil.",
                },
                MistakeItem {
                    wrong: "I should study harder for yesterday's test.",
                    right: "I should have studied harder for yesterday's test.",
                    reason: "Karena tesnya sudah lewat kemarin, gunakan 'should have + Verb 3' ('should have studied').",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Temanmu bingung memilih antara dua tawaran kerja. Bagaimana cara memberi saran dengan pola 'If I were you'?",
                    options: vec![
                        "If I am you, I will pick the closer location.",
                        "If I were you, I would pick the closer location.",
                        "If I was you, I picked the closer location.",
                        "If I were you, I have picked the closer location.",
                    ],
                    answer_index: 1,
                    explanation: "Pola baku untuk memosisikan diri sebagai orang lain adalah 'If I were you, I would + Verb 1'.",
                },
                QuizItem {
                    question: "Manakah kalimat yang tepat untuk mengungkapkan penyesalan 'Seharusnya tadi aku bawa payung'?",
                    options: vec![
                        "I should bring an umbrella earlier.",
                        "I should have brought an umbrella earlier.",
                        "I must brought an umbrella earlier.",
                        "I would bring an umbrella earlier.",
                    ],
                    answer_index: 1,
                    explanation: "Penyesalan atas tindakan yang terlewat di masa lalu menggunakan 'should have + Verb 3' ('brought').",
                },
            ],
        },
        Chapter {
            id: 16,
            part: "Bagian IV • Tingkat Lanjut: Nuansa Emosi, Logika & Kalimat Dewasa",
            number_label: "Bab 16",
            title: "Cheat Sheet Anti-Indonesianisms & Sistem Latihan 20 Menit Sehari",
            subtitle: "Membersihkan kebiasaan terjemahan kata-per-kata khas Indonesia serta panduan rutinitas latihan aktif agar lidahmu terbiasa berpikir dalam bahasa Inggris.",
            level: "Semua Level",
            read_minutes: 11,
            core_analogy: "Belajar bahasa Inggris tanpa melatih otot mulut itu seperti membaca buku panduan berenang di atas kasur: kamu hafal semua teorinya, tapi tetap panik saat masuk ke air. Dua puluh menit latihan aktif bersuara setiap hari jauh lebih ampuh daripada belajar tiga jam tapi hanya seminggu sekali.",
            sections: vec![
                SectionBlock {
                    heading: "1. Mengapa Terjemahan Kata-per-Kata Sering Terdengar Aneh?",
                    paragraphs: vec![
                        "Setiap bahasa punya cara membungkus ide yang unik. Dalam bahasa Indonesia, kita bilang 'Terima kasih sebelumnya', 'Badan saya tidak enak', atau 'Saya pernah ke Bali'. Jika diterjemahkan per kata ke bahasa Inggris, penutur asli tetap bisa menebak maksudmu, tetapi kalimatnya terasa asing.",
                        "Mengganti kebiasaan 'Indonesianisms' ini dengan ungkapan autentik akan langsung membuatmu terdengar seolah sudah bertahun-tahun bergaul di lingkungan internasional.",
                    ],
                    bullets: vec![
                        "Jangan bilang 'Thanks before' → Katakan 'Thanks in advance!' atau 'Appreciate it!'",
                        "Jangan bilang 'My body is not delicious' → Katakan 'I'm not feeling well' atau 'I'm feeling under the weather.'",
                        "Jangan bilang 'I ever go to...' → Katakan 'I've been to...' (Saya pernah ke...).",
                        "Jangan bilang 'Please repeat again' → Katakan 'Could you say that again?' atau 'Sorry, I missed that.'",
                        "Jangan bilang 'What is your job?' secara mendadak → Katakan 'What do you do for a living?' atau 'What kind of work do you do?'",
                    ],
                    formulas: vec![],
                },
                SectionBlock {
                    heading: "2. Rutinitas 20 Menit Sehari (Tanpa Perlu Partner Bule)",
                    paragraphs: vec![
                        "Kamu bisa melatih kefasihan dari kamar kosmu sendiri dengan membagi 20 menit waktu luang menjadi empat sesi singkat yang menyenangkan:",
                    ],
                    bullets: vec![
                        "Menit 0–5 (Active Shadowing): Putar audio pelafalan di buku ini, dengarkan intonasinya, lalu tirukan dengan suara lantang—jangan cuma dibaca di dalam hati!",
                        "Menit 5–10 (Live Narration / Monolog): Ceritakan apa yang sedang kamu lihat atau lakukan secara spontan ('I'm making tea right now. Tonight I'm going to finish chapter sixteen.').",
                        "Menit 10–15 (One-Minute Storytelling): Pilih satu kejadian hari ini (misalnya pelanggan unik di toko atau bug kode yang berhasil diperbaiki) dan ceritakan selama 60 detik tanpa berhenti.",
                        "Menit 15–20 (Active Recall sebelum tidur): Tutup buku, lalu ucapkan 3 kalimat baru yang kamu pelajari hari ini dengan kata-katamu sendiri.",
                    ],
                    formulas: vec![],
                },
            ],
            tables: vec![
                TableBlock {
                    title: "10 Jebakan Khas Indonesia vs Ungkapan Native Speaker",
                    headers: vec!["❌ Terjemahan Mentah Indonesia", "✅ Ungkapan Native yang Alami", "Catatan Penting"],
                    rows: vec![
                        vec!["Thanks before.", "Thanks in advance!", "Frasa 'thanks before' tidak dikenal di bahasa Inggris."],
                        vec!["I am boring.", "I am bored.", "'Boring' = membosankan; 'Bored' = merasa bosan."],
                        vec!["I ever went to Jakarta.", "I've been to Jakarta.", "Gunakan Present Perfect untuk pengalaman."],
                        vec!["Wait a minute, I want to toilet.", "Excuse me, I need to use the restroom.", "Lebih sopan dan natural di tempat umum."],
                        vec!["My phone is lowbat.", "My phone is dying. / My battery is low.", "'Lowbat' adalah singkatan buatan lokal."],
                        vec!["Don't be noisy, I'm still busy.", "Keep it down a bit, I'm still working.", "'Keep it down' jauh lebih sopan daripada 'Don't be noisy'."],
                        vec!["I'm still on the way.", "I'm on my way! / Almost there!", "Tambahkan 'my' di antara 'on' dan 'way'."],
                        vec!["Long time no see you.", "Long time no see!", "Idiom aslinya berhenti di kata 'see' tanpa 'you'."],
                        vec!["What's your hobby?", "What do you like doing in your free time?", "Terdengar jauh lebih alami untuk obrolan dewasa."],
                        vec!["Keep spirit!", "Hang in there! / You got this!", "'Keep spirit' tidak dipakai native; gunakan 'You got this!'."],
                    ],
                },
            ],
            examples: vec![
                ExampleSentence {
                    en: "Thanks in advance for reviewing the code—let me know if anything looks off!",
                    phonetic: "thenks in ed-vans for ri-vyu-ing dhe koud—let mi nou if e-ni-thing luks of",
                    id: "Terima kasih sebelumnya sudah mengecek kodenya—kabari aku kalau ada yang kelihatan aneh!",
                    context: "'Looks off' = terasa janggal / ada yang salah",
                },
                ExampleSentence {
                    en: "My phone is about to die, so I'll text you as soon as I plug it in at home.",
                    phonetic: "mai foun iz e-baut tu dai, so ail tekst yu ez suun ez ai plag it in et houm",
                    id: "HP-ku udah mau mati nih, jadi nanti aku chat begitu aku colokin cas di rumah.",
                    context: "Pengganti 'my phone is lowbat' yang 100% natural",
                },
                ExampleSentence {
                    en: "Hang in there! Only one hour left until the shift wraps up—you got this!",
                    phonetic: "heng in dher! oun-li wan au-er left an-til dhe shift reps ap—yu got dhis",
                    id: "Semangat, bertahan bentar lagi! Tinggal satu jam sampai shift kelar—kamu pasti bisa!",
                    context: "Pengganti 'Keep spirit!' yang dipakai manusia sungguhan",
                },
            ],
            dialogue: DialogueBlock {
                scenario: "Kelulusan Buku & Langkah Selanjutnya Menuju Kefasihan",
                lines: vec![
                    DialogueLine {
                        speaker: "Mentor",
                        en: "Look at that—you made it all the way through all sixteen chapters! How are you feeling now?",
                        id: "Lihat tuh—kamu berhasil menuntaskan seluruh enam belas bab! Gimana perasaanmu sekarang?",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "Honestly, everything clicks so much better now. Instead of translating word by word, I can actually feel how sentences flow.",
                        id: "Jujur, semuanya nyambung jauh lebih jelas sekarang. Alih-alih nerjemahin kata per kata, aku beneran bisa ngerasain alur kalimatnya.",
                    },
                    DialogueLine {
                        speaker: "Mentor",
                        en: "That's the biggest breakthrough you can have. Remember: don't worry about making small mistakes when you speak.",
                        id: "Itu terobosan terbesar yang bisa kamu capai. Ingat: jangan takut bikin kesalahan kecil pas ngomong.",
                    },
                    DialogueLine {
                        speaker: "Haikal",
                        en: "For sure! I'm gonna stick to the 20-minute daily routine and keep upgrading this app whenever I learn new phrases.",
                        id: "Pasti! Aku bakal jalanin rutinitas 20 menit sehari dan terus ngembangin aplikasi ini tiap kali nemu frasa baru.",
                    },
                    DialogueLine {
                        speaker: "Mentor",
                        en: "You got this, Haikal! Keep building, keep speaking out loud, and enjoy the journey.",
                        id: "Kamu pasti bisa, Haikal! Terus berkarya, terus latihan bersuara lantang, dan nikmati prosesnya.",
                    },
                ],
            },
            mistakes: vec![
                MistakeItem {
                    wrong: "Keep spirit for your exam tomorrow!",
                    right: "You got this! / Best of luck on your exam tomorrow!",
                    reason: "'Keep spirit' adalah terjemahan langsung dari 'Tetap semangat' yang tidak dikenal penutur asli.",
                },
                MistakeItem {
                    wrong: "Sorry, my phone was lowbat yesterday.",
                    right: "Sorry, my phone died yesterday.",
                    reason: "Penutur asli menggunakan 'my phone died' (baterai habis total) atau 'my battery was low'.",
                },
            ],
            quiz: vec![
                QuizItem {
                    question: "Jika temanmu sedang kelelahan kerja dan kamu ingin menyemangatinya seperti penutur asli, kalimat mana yang paling tepat?",
                    options: vec![
                        "Keep spirit, my friend!",
                        "Hang in there, you got this!",
                        "Always spirit for working!",
                        "Don't lowbat your spirit!",
                    ],
                    answer_index: 1,
                    explanation: "'Hang in there, you got this!' adalah ungkapan penyemangat paling alami dan hangat dalam bahasa Inggris.",
                },
                QuizItem {
                    question: "Bagaimana cara alami mengatakan 'Baterai HP saya tinggal sedikit / sudah mau mati'?",
                    options: vec![
                        "My handphone is lowbat.",
                        "My phone is about to die. / My battery is low.",
                        "My phone has lowbat condition.",
                        "My battery is dying lowbat.",
                    ],
                    answer_index: 1,
                    explanation: "'My phone is about to die' atau 'My battery is low' adalah bentuk baku yang dipakai sehari-hari.",
                },
            ],
        },
    ]
}
