//! Frame-exact 1.3x Indonesian narration subtitle cues (2–6 word rhythmic phrases, zero trailing period).

use fframes_geoverum_kit::typography::EditorialCue;

pub const SUBTITLE_CUES: &[EditorialCue<'static>] = &[
    // 0.00s–4.85s (f1..=145): Sebelum tahun 1988, jam tangan orang di Bali selalu sama dengan Jakarta.
    EditorialCue { start_f: 2.0, end_f: 44.0, text: "Sebelum tahun 1988" },
    EditorialCue { start_f: 45.0, end_f: 92.0, text: "jam tangan orang di Bali" },
    EditorialCue { start_f: 93.0, end_f: 144.0, text: "selalu sama dengan Jakarta" },

    // 5.05s–11.35s (f152..=341): Sedangkan warga Pontianak di Kalimantan Barat justru lebih cepat 1 jam daripada Jawa Tengah, meski berada di garis bujur yang hampir sama.
    EditorialCue { start_f: 152.0, end_f: 204.0, text: "Sedangkan warga Pontianak" },
    EditorialCue { start_f: 205.0, end_f: 245.0, text: "di Kalimantan Barat" },
    EditorialCue { start_f: 246.0, end_f: 288.0, text: "justru lebih cepat 1 jam" },
    EditorialCue { start_f: 289.0, end_f: 316.0, text: "daripada Jawa Tengah" },
    EditorialCue { start_f: 317.0, end_f: 342.0, text: "di garis bujur yang hampir sama" },

    // 11.55s–15.85s (f347..=476): Keanehan itu dulunya diatur lewat Keputusan Presiden tahun 1963.
    EditorialCue { start_f: 348.0, end_f: 400.0, text: "Keanehan itu dulunya diatur" },
    EditorialCue { start_f: 401.0, end_f: 475.0, text: "lewat Keputusan Presiden 1963" },

    // 16.10s–25.45s (f483..=764): Pada masa itu, turis mancanegara yang ingin ke Bali hampir semuanya harus transit lewat Jakarta, sehingga pemerintah menyamakan waktu Bali ke Waktu Indonesia Barat agar jadwal penerbangan mudah diatur.
    EditorialCue { start_f: 484.0, end_f: 534.0, text: "Pada masa itu, turis ke Bali" },
    EditorialCue { start_f: 535.0, end_f: 582.0, text: "hampir semuanya harus transit" },
    EditorialCue { start_f: 583.0, end_f: 616.0, text: "lewat Jakarta" },
    EditorialCue { start_f: 617.0, end_f: 672.0, text: "sehingga Bali disamakan" },
    EditorialCue { start_f: 673.0, end_f: 716.0, text: "ke Waktu Indonesia Barat" },
    EditorialCue { start_f: 717.0, end_f: 764.0, text: "agar jadwal terbang mudah diatur" },

    // 25.65s–28.90s (f770..=867): Sebaliknya, seluruh Pulau Kalimantan disatukan ke Waktu Indonesia Tengah.
    EditorialCue { start_f: 770.0, end_f: 818.0, text: "Sebaliknya, seluruh Kalimantan" },
    EditorialCue { start_f: 819.0, end_f: 867.0, text: "disatukan ke Waktu Indonesia Tengah" },

    // 29.10s–35.35s (f873..=1060): Begitu Bandara Ngurah Rai mulai melayani penerbangan internasional langsung dan jaringan telekomunikasi membaik, pembagian lama itu terasa janggal.
    EditorialCue { start_f: 874.0, end_f: 928.0, text: "Begitu Bandara Ngurah Rai" },
    EditorialCue { start_f: 929.0, end_f: 978.0, text: "melayani penerbangan langsung" },
    EditorialCue { start_f: 979.0, end_f: 1018.0, text: "dan telekomunikasi membaik" },
    EditorialCue { start_f: 1019.0, end_f: 1060.0, text: "pembagian lama terasa janggal" },

    // 35.50s–46.75s (f1065..=1402): Presiden Soeharto lalu menerbitkan Keputusan Presiden Nomor 41 Tahun 1987 yang mulai berlaku pada 1 Januari 1988, aturan yang masih dipakai BMKG hingga hari ini.
    EditorialCue { start_f: 1066.0, end_f: 1126.0, text: "Presiden Soeharto menerbitkan" },
    EditorialCue { start_f: 1127.0, end_f: 1190.0, text: "Keppres Nomor 41 Tahun 1987" },
    EditorialCue { start_f: 1191.0, end_f: 1244.0, text: "yang mulai berlaku pada" },
    EditorialCue { start_f: 1245.0, end_f: 1320.0, text: "1 Januari 1988" },
    EditorialCue { start_f: 1321.0, end_f: 1402.0, text: "masih dipakai BMKG hingga hari ini" },

    // 47.05s–51.15s (f1412..=1534): Pada malam tahun baru itu, warga Bali memajukan jamnya 1 jam ke Waktu Indonesia Tengah.
    EditorialCue { start_f: 1412.0, end_f: 1456.0, text: "Pada malam tahun baru itu" },
    EditorialCue { start_f: 1457.0, end_f: 1498.0, text: "warga Bali memajukan jamnya" },
    EditorialCue { start_f: 1499.0, end_f: 1534.0, text: "1 jam ke WITA" },

    // 51.35s–56.95s (f1541..=1708): Sementara warga Kalimantan Barat dan Kalimantan Tengah memundurkan jamnya ke Waktu Indonesia Barat mengikuti garis bujur alaminya.
    EditorialCue { start_f: 1542.0, end_f: 1604.0, text: "Sementara Kalbar dan Kalteng" },
    EditorialCue { start_f: 1605.0, end_f: 1656.0, text: "memundurkan jamnya ke WIB" },
    EditorialCue { start_f: 1657.0, end_f: 1708.0, text: "mengikuti garis bujur alaminya" },

    // 57.15s–62.45s (f1715..=1890): Sejak saat itulah Pulau Kalimantan terbelah dua zona waktu, dan Bali menyamakan jamnya dengan Singapura.
    EditorialCue { start_f: 1715.0, end_f: 1770.0, text: "Sejak saat itulah" },
    EditorialCue { start_f: 1771.0, end_f: 1814.0, text: "Kalimantan terbelah dua zona waktu" },
    EditorialCue { start_f: 1815.0, end_f: 1895.0, text: "dan Bali sama jamnya dengan Singapura" },
];
