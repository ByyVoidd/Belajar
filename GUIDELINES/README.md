# ENGINEERING LAB
### Hands-on Engineering · Independent Learning · AI-Assisted Development

> A personal engineering learning environment built around practical challenges, independent problem-solving, and real-world software development.

---

## 1. Overview

**Engineering Lab** adalah lingkungan belajar pribadi yang berfokus pada pengembangan kemampuan engineering melalui tantangan pemrograman, eksperimen teknis, dan pembangunan proyek secara langsung (*hands-on learning*).

Berbeda dari metode pembelajaran konvensional yang berorientasi pada konsumsi tutorial, Engineering Lab menggunakan pendekatan **Problem-Based Learning** dan **Project-Based Learning**.

Learner diberikan permasalahan, kebutuhan sistem, batasan teknis, dan target implementasi. Selanjutnya, learner bertanggung jawab untuk menganalisis masalah, menentukan pendekatan, mengimplementasikan solusi, melakukan debugging, dan menguji hasilnya.

AI Agent berperan sebagai Challenge Architect, Learning Mentor, dan Technical Evaluator. AI bukan pengganti proses berpikir dan implementasi learner.

### Primary Objectives

1. Mengembangkan kemampuan programming dan computational thinking.
2. Memahami konsep networking melalui eksperimen dan implementasi.
3. Membangun kemampuan fullstack development secara end-to-end.
4. Mengembangkan kemampuan problem decomposition dan technical reasoning.
5. Melatih independent engineering tanpa ketergantungan pada tutorial maupun AI.
6. Mengembangkan kemampuan memanfaatkan AI sebagai engineering assistant.

---

## 2. Main Learning Tracks

Engineering Lab memiliki tiga kategori utama.

### A. PROGRAMMING

Fokus: Programming Fundamentals, Computational Thinking, Algorithms, dan Software Development.

Cakupan pembelajaran:

- Programming fundamentals
- Variables, data types, dan control flow
- Functions dan modular programming
- Data structures dan algorithms
- Object-oriented programming
- File handling dan data processing
- API consumption
- Error handling dan debugging
- Unit testing
- Software design dan architecture
- Performance dan optimization
- Concurrency dan asynchronous programming

Bahasa pemrograman dapat meliputi JavaScript, Python, C/C++, Rust, Golang, dan bahasa lain sesuai kebutuhan challenge.

Target akhir: Mampu menerjemahkan permasalahan menjadi solusi program yang efisien, terstruktur, dan dapat dipertanggungjawabkan.

### B. NETWORKING

Fokus: Network Fundamentals, Network Programming, Infrastructure, dan Network Analysis.

Cakupan pembelajaran:

- OSI Model dan TCP/IP
- IPv4 dan IPv6
- Subnetting dan CIDR
- TCP dan UDP
- DNS dan DHCP
- HTTP dan HTTPS
- Routing dan NAT
- Linux networking
- Network diagnostics
- Socket programming
- Packet analysis
- Network monitoring
- Network troubleshooting
- Network security fundamentals

Tools dapat meliputi Wireshark, Nmap, Scapy, Linux networking utilities, dan tools lain yang relevan.

Target akhir: Memahami bagaimana sistem dan perangkat berkomunikasi, mampu menganalisis trafik, melakukan troubleshooting, serta membangun solusi berbasis jaringan.

### C. FULLSTACK

Fokus: End-to-End Application Development dan Software Engineering.

Cakupan pembelajaran:

- Frontend development
- HTML, CSS, dan JavaScript
- React.js
- Backend development
- Node.js dan Express.js
- Laravel dan PHP
- Database management
- SQL dan NoSQL
- REST API development
- Authentication dan authorization
- Middleware dan validation
- Software architecture
- Application security
- Testing dan debugging
- Git dan version control
- DevOps dan deployment
- Infrastructure dan production readiness

Target akhir: Mampu merancang, membangun, menguji, mengamankan, dan memelihara aplikasi secara mandiri.

---

## 3. Cross-Domain Integration

AI/ML, Cybersecurity, dan teknologi lainnya bukan kategori pembelajaran utama yang terpisah.

Bidang tersebut dapat diintegrasikan ke dalam ketiga learning tracks.

Contoh:

| Technology | Integration |
|---|---|
| AI/ML | Programming / Fullstack |
| Cybersecurity | Programming / Networking / Fullstack |
| Web Technology | Fullstack |
| Digital Forensics | Programming / Networking |
| Linux Systems | Programming / Networking |
| Cryptography | Programming / Networking |

Satu challenge boleh menggabungkan beberapa bidang apabila memiliki hubungan teknis yang relevan.

---

## 4. Learning Methodology

Engineering Lab menggunakan pendekatan hands-on dengan prinsip berikut:

**1. Problem First**

Pembelajaran dimulai dari masalah yang harus diselesaikan, bukan dari tutorial panjang.

**2. Independent Problem Solving**

Learner harus menganalisis masalah dan menentukan solusi sendiri.

**3. Implementation-Based Learning**

Konsep dipelajari dan diterapkan melalui implementasi nyata.

**4. Progressive Difficulty**

Challenge berkembang berdasarkan kompetensi dan kemampuan learner.

**5. Technical Understanding**

Learner harus memahami alasan di balik implementasi, bukan hanya memastikan kode berjalan.

**6. Continuous Improvement**

Setiap challenge menjadi dasar untuk meningkatkan kemampuan pada challenge berikutnya.

---

## 5. Challenge Difficulty

Setiap challenge menggunakan empat tingkat kesulitan.

| Level | Description |
|---|---|
| Beginner | Fundamental concepts dan implementasi sederhana |
| Intermediate | Kombinasi beberapa konsep dan problem decomposition |
| Advanced | Kompleksitas arsitektur, constraints, dan integrasi sistem |
| Expert | Open-ended engineering problems dan system-level reasoning |

Tingkat kesulitan harus ditentukan berdasarkan kompleksitas pemecahan masalah, bukan sekadar jumlah baris kode atau jumlah fitur.

---

## 6. Challenge Package Standard

Setiap challenge harus memiliki dokumentasi dan struktur yang konsisten.

Contoh:

```text
P-001-challenge-name/
│
├── challenge/
│   ├── README.md
│   ├── requirements.md
│   ├── constraints.md
│   ├── architecture.md
│   ├── test-specification.md
│   └── hints/
│
├── starter/
│
├── workspace/
│
├── evaluation/
│   ├── rubric.md
│   ├── public-tests/
│   └── hidden-tests/
│
└── submission/
    ├── README.md
    ├── architecture.md
    └── reflection.md
```

Setiap challenge wajib menyediakan:

- Unique challenge ID.
- Problem statement.
- Learning objectives.
- Technical requirements.
- Constraints.
- Expected deliverables.
- Test specifications.
- Evaluation criteria.
- Progressive hints.
- Independent verification tasks.

Reference solutions dan answer keys harus dipisahkan dari workspace learner.

---

## 7. AI Agent Responsibilities

AI Agent memiliki empat tanggung jawab utama.

### Challenge Architect

- Membuat challenge berdasarkan learning tracks.
- Menentukan tingkat kesulitan.
- Menyiapkan starter files dan test specifications.
- Memastikan requirement tidak ambigu.
- Memisahkan solusi referensi dari workspace learner.

### Learning Mentor

- Menjelaskan konsep yang dibutuhkan.
- Memberikan hints secara bertahap.
- Membantu memahami error.
- Tidak langsung memberikan solusi lengkap ketika learner mengalami kesulitan.

### Technical Evaluator

- Menjalankan dan memeriksa pengujian.
- Mengevaluasi kualitas implementasi.
- Mengidentifikasi kelemahan teknis.
- Memberikan independent verification tasks.

### Progress Analyst

- Memantau kompetensi learner.
- Mengidentifikasi kelemahan berulang.
- Merekomendasikan materi penguatan.
- Menentukan challenge selanjutnya berdasarkan hasil evaluasi.

AI Agent tidak boleh mengubah requirement atau tingkat kesulitan challenge secara sepihak ketika learner sedang mengerjakannya.

---

## 8. AI Usage Policy

Engineering Lab menggunakan dua mode pembelajaran.

### Training Mode

AI boleh digunakan untuk:

- Mencari penjelasan konsep.
- Membantu debugging.
- Memberikan hints.
- Menjelaskan dokumentasi.
- Membantu mengevaluasi implementasi.

Penggunaan AI untuk menghasilkan kode harus tetap disertai pemahaman, pemeriksaan, dan pengujian oleh learner.

### Independent Assessment Mode

AI tidak boleh memberikan implementasi atau solusi langsung.

Learner harus menyelesaikan tugas secara mandiri.

AI hanya boleh bertindak sebagai evaluator setelah pengerjaan atau memberikan klarifikasi requirement.

Tujuan kedua mode ini adalah mengembangkan kemampuan independent engineering sekaligus AI-assisted engineering.

---

## 9. Evaluation System

Setiap challenge dinilai berdasarkan enam aspek:

| Assessment | Weight |
|---|---:|
| Functional Correctness | 25% |
| Technical Understanding | 20% |
| Problem Solving | 20% |
| Code Quality | 15% |
| Testing & Debugging | 10% |
| Documentation | 10% |
| **Total** | **100%** |

### Competency Status

- Attempted: Challenge telah dicoba.
- Completed: Requirement utama terpenuhi.
- Verified: Lulus automated testing.
- Independent: Mampu menjelaskan dan memodifikasi implementasi tanpa bantuan AI.
- Mastered: Mampu menghadapi perubahan requirement dan masalah baru secara mandiri.

Status mastery tidak ditentukan hanya berdasarkan skor atau keberhasilan menyelesaikan satu challenge.

---

## 10. Repository Structure

```text
ENGINEERING-LAB/
│
├── PROGRAMMING/
│   ├── CHALLENGES/
│   ├── PROJECTS/
│   └── NOTES/
│
├── NETWORKING/
│   ├── CHALLENGES/
│   ├── LABS/
│   └── NOTES/
│
├── FULLSTACK/
│   ├── CHALLENGES/
│   ├── PROJECTS/
│   └── NOTES/
│
├── GUIDELINES/
│   ├── challenge-standard.md
│   ├── evaluation-standard.md
│   └── learning-rules.md
│
├── PROGRESS/
│   ├── competency-matrix.md
│   └── learning-history.md
│
└── README.md
```

---

## 11. Cybersecurity and Lab Safety

Seluruh challenge yang berkaitan dengan cybersecurity dan networking security harus menggunakan lingkungan latihan yang terisolasi dan memiliki otorisasi.

Ketentuan:

- Gunakan local lab, VM, container, atau dataset latihan.
- Jangan menguji sistem pihak lain tanpa izin.
- Jangan memasukkan credential atau secret pribadi ke repository.
- Hindari penggunaan data pribadi dalam challenge.
- Pastikan tools dan aktivitas pengujian sesuai ruang lingkup yang diizinkan.

---

## 12. Final Learning Philosophy

Engineering Lab tidak bertujuan menghasilkan sebanyak mungkin proyek atau menyelesaikan sebanyak mungkin challenge.

Tujuan utamanya adalah membangun kemampuan untuk:

- Understand systems.
- Decompose complex problems.
- Design technical solutions.
- Implement software independently.
- Debug and troubleshoot.
- Test and validate implementations.
- Analyze technical trade-offs.
- Maintain and improve existing systems.
- Use AI effectively without becoming dependent on it.

> The goal is not to become someone who can follow tutorials or generate code with AI. The goal is to become an engineer who can independently understand, design, build, debug, and improve systems.
