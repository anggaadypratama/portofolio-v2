use std::collections::HashMap;

use laravel::db::seeder;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::time::civil::{self, Date};

use crate::models::{
    Certification, Contact, Education, Experience, Inquiry, InquiryStatus, Profile, Project, ProjectImage, ProjectLink,
    SkillCategory, Tool, User,
};

fn demo_url(path: &str) -> String {
    format!("/demo/{path}")
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    admin_user().await?;
    portfolio().await?;

    Ok(())
}

async fn admin_user() -> laravel::Result<User> {
    let email = "anggaadypratama@gmail.com";

    if let Some(user) = User::query().filter(User::email.eq(email)).first().await? {
        return Ok(user);
    }

    create!(User::factory() {
        name: "Angga Ady Pratama",
        email: email,
        password_hash: "mbv188zk58"
    })
    .await
}

#[seeder]
pub async fn portfolio() -> laravel::Result<()> {
    let user = admin_user().await?;

    seed_profile(&user).await?;
    let experiences = seed_experiences().await?;
    let tools = seed_skills().await?;
    seed_projects(&experiences, &tools).await?;
    seed_educations().await?;
    seed_certifications().await?;
    seed_contacts().await?;
    seed_inquiries().await?;

    Ok(())
}

async fn seed_profile(user: &User) -> laravel::Result<()> {
    if Profile::query()
        .filter(Profile::user_id.eq(user.id))
        .filter(Profile::deleted_at.is_null())
        .first()
        .await?
        .is_some()
    {
        return Ok(());
    }

    create!(Profile {
        user,
        headline: "Frontend Engineer · Atomic Design & Web Performance",
        about: "Frontend Engineer dengan pengalaman 6+ tahun membangun aplikasi web yang skalabel dan aksesibel di LMS, marketplace, HCM, portal pemerintah, dan CMS. Memimpin tim frontend 3 orang, berfokus pada arsitektur komponen reusable, strategi rendering modern (SSR, SSG, ISR, CSR), Core Web Vitals, serta pengujian otomatis dengan Vitest dan Playwright.",
        location: "Bandung, Indonesia",
        avatar_url: demo_url("avatar.svg"),
    })
    .await?;

    Ok(())
}

type ExperienceSeed = (
    &'static str,
    &'static str,
    &'static str,
    Date,
    Option<Date>,
    &'static str,
);
type SkillCategorySeed = (&'static str, i32, Vec<(&'static str, &'static str)>);

async fn seed_experiences() -> laravel::Result<HashMap<String, Uuid>> {
    let mut map = HashMap::new();

    let rows: Vec<ExperienceSeed> = vec![
        (
            "PT Walden Global Service",
            "Frontend Engineer",
            "Penuh waktu",
            civil::date(2023, 9, 1),
            None,
            "Merancang arsitektur frontend skalabel dengan komponen reusable dan Atomic Design di 5 jenis produk (LMS, marketplace, HCM, portal pemerintah, CMS), mengurangi duplikasi UI dan memudahkan pengembangan fitur baru.\nMemimpin delivery frontend dalam tim 3 orang dan menangani perbaikan performa aplikasi klien 400+ halaman (mobile & desktop) dengan partial rendering, lazy loading, dan tree shaking — menurunkan rata-rata waktu muat dari ~2 detik menjadi di bawah 1 detik.\nMeningkatkan skor Lighthouse rata-rata dari ~50 (SEO puncak 70) menjadi 92 Performance, 92 Accessibility, 100 Best Practices, dan 100 SEO melalui SSR, SSG, ISR, dan CSR di Next.js, REST API, TanStack Query, dan WebSocket.\nMemperkuat keamanan aplikasi klien (mitigasi XSS/CSRF, konfigurasi CSP, validasi formulir, secure cookies) dan memperkenalkan unit test Vitest/Bun serta end-to-end test Playwright.\nMeningkatkan technical SEO dan GEO serta i18n statis/dinamis agar halaman utama tetap dapat dirayapi mesin pencari dan platform AI.",
        ),
        (
            "Techpolitan Indonesia Persada",
            "Unity Developer",
            "Penuh waktu (Remote)",
            civil::date(2022, 3, 1),
            Some(civil::date(2023, 10, 31)),
            "Membangun aplikasi metaverse Android multiplayer dengan Unity, C#, dan Photon Fusion yang mendukung sesi uji coba 20 pemain secara bersamaan.\nMenurunkan ukuran build Android dari 1,5 GB menjadi 30 MB melalui on-demand asset delivery, occlusion culling, impostor, serta kompresi shader dan tekstur; menangani rilis Google Play Store.",
        ),
        (
            "Telkom University",
            "Full-Stack Developer (Freelance)",
            "Freelance",
            civil::date(2022, 9, 1),
            Some(civil::date(2022, 11, 30)),
            "Mengembangkan aplikasi metaverse berbasis web untuk kebutuhan demonstrasi dan penelitian kampus.",
        ),
        (
            "PT Sagara Technology",
            "Frontend Developer (Freelance)",
            "Freelance",
            civil::date(2020, 7, 1),
            Some(civil::date(2020, 12, 31)),
            "Membangun portal legal dan CMS BUMDes untuk bank nasional Indonesia, termasuk perbaikan layout dan integrasi API.",
        ),
        (
            "PT Hipe Indonesia",
            "Frontend Developer Intern",
            "Magang",
            civil::date(2019, 7, 1),
            Some(civil::date(2019, 10, 31)),
            "Membantu integrasi API dan perbaikan tampilan antarmuka pada produk digital klien.",
        ),
    ];

    for (company, role, employment, start, end, description) in rows {
        let existing = Experience::query()
            .filter(Experience::company_name.eq(company))
            .filter(Experience::role_title.eq(role))
            .first()
            .await?;

        let experience = match existing {
            Some(experience) => experience,
            None => {
                create!(Experience {
                    company_name: company,
                    role_title: role,
                    employment_type: employment,
                    start_date: start,
                    end_date: end,
                    description: description,
                })
                .await?
            }
        };

        map.insert(company.to_string(), experience.id);
    }

    Ok(map)
}

async fn seed_skills() -> laravel::Result<HashMap<String, Uuid>> {
    let categories: Vec<SkillCategorySeed> = vec![
        (
            "Bahasa Pemrograman",
            1,
            vec![
                ("TypeScript", "typescript"),
                ("JavaScript", "javascript"),
                ("Go", "go"),
                ("SQL", "sql"),
                ("C#", "csharp"),
            ],
        ),
        (
            "Frontend",
            2,
            vec![
                ("React", "react"),
                ("Next.js", "nextjs"),
                ("Vue.js", "vuejs"),
                ("TanStack Query", "tanstack-query"),
                ("Tailwind CSS", "tailwind-css"),
                ("Svelte", "svelte"),
                ("Inertia", "inertia"),
            ],
        ),
        (
            "Backend & Runtime",
            3,
            vec![
                ("Node.js", "nodejs"),
                ("Bun", "bun"),
                ("NestJS", "nestjs"),
                ("Express", "express"),
                ("Hono", "hono"),
                ("Rust", "rust"),
                ("Laravel for Rust", "laravel-for-rust"),
            ],
        ),
        (
            "Database & ORM",
            4,
            vec![
                ("PostgreSQL", "postgresql"),
                ("MySQL", "mysql"),
                ("SQLite", "sqlite"),
                ("GORM", "gorm"),
            ],
        ),
        (
            "Testing & Performa",
            5,
            vec![
                ("Vitest", "vitest"),
                ("Playwright", "playwright"),
                ("Lighthouse", "lighthouse"),
            ],
        ),
        (
            "Tools & Platform",
            6,
            vec![
                ("Git", "git"),
                ("Docker", "docker"),
                ("Figma", "figma"),
                ("Unity", "unity"),
            ],
        ),
        (
            "AI & Integrasi",
            7,
            vec![
                ("REST API", "rest-api"),
                ("WebSocket", "websocket"),
                ("LLM Integration", "llm-integration"),
                ("MCP", "mcp"),
            ],
        ),
    ];

    let mut tools = HashMap::new();

    for (name, order, tool_rows) in categories {
        let category = match SkillCategory::query()
            .filter(SkillCategory::name.eq(name))
            .first()
            .await?
        {
            Some(category) => category,
            None => {
                create!(SkillCategory {
                    name: name,
                    display_order: order,
                })
                .await?
            }
        };

        for (tool_name, icon_slug) in tool_rows {
            let tool = match Tool::query().filter(Tool::name.eq(tool_name)).first().await? {
                Some(tool) => tool,
                None => {
                    create!(Tool {
                        category_id: category.id,
                        name: tool_name,
                        icon_url: demo_url(&format!("tools/{icon_slug}.svg")),
                    })
                    .await?
                }
            };

            tools.insert(tool_name.to_string(), tool.id);
        }
    }

    Ok(tools)
}

struct ProjectSeed {
    title: &'static str,
    slug: &'static str,
    experience: Option<&'static str>,
    overview: &'static str,
    description: &'static str,
    start: Date,
    end: Option<Date>,
    featured: bool,
    tools: Vec<&'static str>,
    links: Vec<(&'static str, &'static str)>,
    images: Vec<(&'static str, Option<&'static str>, bool, i32)>,
}

async fn seed_projects(experiences: &HashMap<String, Uuid>, tools: &HashMap<String, Uuid>) -> laravel::Result<()> {
    let projects = vec![
        ProjectSeed {
            title: "Nusantara Learning Platform",
            slug: "nusantara-learning-platform",
            experience: Some("PT Walden Global Service"),
            overview: "Platform LMS multi-peran dengan 400+ halaman yang dioptimalkan untuk performa, SEO, dan aksesibilitas.",
            description: "Platform pembelajaran untuk siswa, pengajar, dan administrator sekolah. Proyek ini menjadi studi kasus utama perbaikan performa: penerapan partial rendering, lazy loading, dan tree shaking menurunkan waktu muat rata-rata di bawah satu detik.\n\nArsitektur frontend dibangun dengan Next.js, TypeScript, dan TanStack Query, dengan data real-time melalui WebSocket. Setiap modul diuji dengan unit test Vitest dan end-to-end test Playwright.\n\nHasil: skor Lighthouse 92 Performance, 92 Accessibility, 100 Best Practices, dan 100 SEO, serta arsitektur komponen yang dipakai ulang di lima jenis produk.",
            start: civil::date(2024, 1, 15),
            end: None,
            featured: true,
            tools: vec![
                "Next.js",
                "TypeScript",
                "TanStack Query",
                "Tailwind CSS",
                "Playwright",
                "Vitest",
            ],
            links: vec![
                ("Studi kasus", "https://example.com/case/nusantara-learning"),
                ("Demo produk", "https://example.com/demo/nusantara-learning"),
            ],
            images: vec![
                (
                    "nusantara-learning",
                    Some("Tampilan utama platform pembelajaran"),
                    true,
                    0,
                ),
                ("lms-gallery", Some("Ringkasan modul dan progres belajar"), false, 1),
            ],
        },
        ProjectSeed {
            title: "Walden Design System",
            slug: "walden-design-system",
            experience: Some("PT Walden Global Service"),
            overview: "Sistem desain berbasis Atomic Design yang menyatukan lima jenis produk ke dalam satu bahasa visual.",
            description: "Sistem desain internal untuk 5 jenis produk (LMS, marketplace, HCM, portal pemerintah, dan CMS). Design token, komponen, dan pola layout dikelola dalam satu paket agar tim dapat membangun fitur baru lebih cepat dan konsisten.\n\nKomponen disusun mengikuti Atomic Design (atoms, molecules, organisms, templates) dengan dokumentasi penggunaan, panduan aksesibilitas, dan lapisan pengujian Vitest.\n\nDampak: duplikasi kode UI berkurang signifikan dan waktu implementasi fitur lintas produk menjadi lebih singkat.",
            start: civil::date(2023, 9, 15),
            end: Some(civil::date(2024, 6, 30)),
            featured: true,
            tools: vec!["React", "TypeScript", "Tailwind CSS", "Figma", "Vitest"],
            links: vec![
                ("Repositori", "https://example.com/repo/walden-design-system"),
                ("Dokumentasi komponen", "https://example.com/docs/walden-design-system"),
            ],
            images: vec![
                (
                    "walden-design-system",
                    Some("Halaman dokumentasi design system"),
                    true,
                    0,
                ),
                ("design-gallery", Some("Komponen inti dan design token"), false, 1),
            ],
        },
        ProjectSeed {
            title: "Arena Metaverse",
            slug: "arena-metaverse",
            experience: Some("Techpolitan Indonesia Persada"),
            overview: "Aplikasi metaverse Android multiplayer dengan Unity dan Photon Fusion untuk sesi 20 pemain bersamaan.",
            description: "Aplikasi Android multiplayer yang dibangun dengan Unity, C#, dan Photon Fusion. Fokus utama adalah kualitas sinkronisasi real-time dan efisiensi distribusi aset.\n\nBuild Android berhasil dipangkas dari 1,5 GB menjadi 30 MB melalui on-demand asset delivery, occlusion culling, impostor, serta kompresi shader dan tekstur. Rilis dikelola sampai ke Google Play Store.",
            start: civil::date(2022, 3, 7),
            end: Some(civil::date(2023, 10, 31)),
            featured: false,
            tools: vec!["Unity", "C#", "Git", "Docker"],
            links: vec![("Google Play Store", "https://example.com/arena-metaverse")],
            images: vec![
                (
                    "arena-metaverse",
                    Some("Arena multiplayer di perangkat Android"),
                    true,
                    0,
                ),
                ("metaverse-gallery", Some("Uji coba sinkronisasi 20 pemain"), false, 1),
            ],
        },
        ProjectSeed {
            title: "Portofolio V2",
            slug: "portofolio-v2",
            experience: None,
            overview: "Situs portofolio pribadi dengan landasan Laravel for Rust, Inertia, Svelte 5, dan Tailwind CSS v4.",
            description: "Situs portofolio yang Anda sedang lihat ini dibangun ulang dengan Laravel for Rust, Inertia v3, dan Svelte 5. Konten profil, pengalaman, proyek, keterampilan, pendidikan, sertifikasi, dan kontak dikelola sepenuhnya dari dashboard admin.\n\nDashboard menggunakan Flowbite dengan struktur komponen Atomic Design, unggahan ikon kontak ke RustFS, inbox inquiry dengan siklus status, serta validasi dan soft delete di seluruh modul.",
            start: civil::date(2026, 12, 1),
            end: None,
            featured: false,
            tools: vec!["Laravel for Rust", "Rust", "Inertia", "Svelte", "Tailwind CSS"],
            links: vec![("Repositori", "https://example.com/repo/portofolio-v2")],
            images: vec![
                ("portofolio-v2", Some("Beranda situs portofolio"), true, 0),
                ("portfolio-gallery", Some("Dashboard admin berbasis Flowbite"), false, 1),
            ],
        },
    ];

    for seed in projects {
        let project = match Project::query().filter(Project::slug.eq(seed.slug)).first().await? {
            Some(project) => project,
            None => {
                create!(Project {
                    title: seed.title,
                    slug: seed.slug,
                    overview: seed.overview,
                    description: seed.description,
                    start_date: seed.start,
                    end_date: seed.end,
                    is_featured: seed.featured,
                    experience_id: seed.experience.and_then(|name| experiences.get(name).copied()),
                })
                .await?
            }
        };

        let tool_ids: Vec<Uuid> = seed.tools.iter().filter_map(|name| tools.get(*name).copied()).collect();
        if !tool_ids.is_empty() {
            project.tools().sync(&tool_ids).await?;
        }

        for (label, url) in seed.links {
            let exists = ProjectLink::query()
                .filter(ProjectLink::project_id.eq(project.id))
                .filter(ProjectLink::label.eq(label))
                .first()
                .await?
                .is_some();

            if !exists {
                create!(ProjectLink {
                    project_id: project.id,
                    label: label,
                    url: url,
                })
                .await?;
            }
        }

        for (image_slug, caption, is_cover, order) in seed.images {
            let image_url = demo_url(&format!("projects/{image_slug}.svg"));
            let exists = ProjectImage::query()
                .filter(ProjectImage::project_id.eq(project.id))
                .filter(ProjectImage::image_url.eq(image_url.as_str()))
                .first()
                .await?
                .is_some();

            if !exists {
                create!(ProjectImage {
                    project_id: project.id,
                    image_url: image_url,
                    caption: caption,
                    is_cover: is_cover,
                    display_order: order,
                })
                .await?;
            }
        }
    }

    Ok(())
}

async fn seed_educations() -> laravel::Result<()> {
    if Education::query().count().await? > 0 {
        return Ok(());
    }

    create!(Education {
        institution_name: "Telkom University",
        degree: "Sarjana Terapan (D4)",
        field_of_study: "Teknologi Rekayasa Multimedia",
        start_date: civil::date(2020, 9, 1),
        end_date: Some(civil::date(2024, 8, 31)),
        gpa: Some("3.9/4.0"),
        description: Some("Bandung, Indonesia. Tugas akhir: Blockchain-Based Decentralized Web Application on Ethereum (Studi Kasus: Super Rarity)."),
    })
    .await?;

    Ok(())
}

async fn seed_certifications() -> laravel::Result<()> {
    if Certification::query().count().await? > 0 {
        return Ok(());
    }

    create!(Certification {
        name: "English Proficiency Test (EPRT)",
        issuing_organization: "Telkom University",
        issue_date: civil::date(2024, 1, 15),
        expiration_date: None,
        credential_id: Some("EPRT-483"),
        credential_url: Some("https://example.com/verify/eprt-483"),
        badge_url: Some(demo_url("cert/eprt.svg")),
    })
    .await?;

    Ok(())
}

async fn seed_contacts() -> laravel::Result<()> {
    if Contact::query().count().await? > 0 {
        return Ok(());
    }

    let rows = [
        (
            "GitHub",
            "anggaadypratama",
            "https://github.com/anggaadypratama",
            "github",
            1,
        ),
        (
            "LinkedIn",
            "anggaadypratama",
            "https://www.linkedin.com/in/anggaadypratama",
            "linkedin",
            2,
        ),
        (
            "Email",
            "anggaadypratama.works@gmail.com",
            "mailto:anggaadypratama.works@gmail.com",
            "email",
            3,
        ),
    ];

    for (platform, username, url, icon, order) in rows {
        create!(Contact {
            platform: platform,
            username: Some(username),
            url: url,
            icon_url: demo_url(&format!("contacts/{icon}.svg")),
            is_active: true,
            display_order: order,
        })
        .await?;
    }

    Ok(())
}

async fn seed_inquiries() -> laravel::Result<()> {
    if Inquiry::query().count().await? > 0 {
        return Ok(());
    }

    let rows = [
        (
            "Sari Wulandari",
            "sari.wulandari@example.com",
            Some("Peluang kerja — Senior Frontend Engineer"),
            "Halo Angga, saya menemukan portofolio Anda dan tertarik dengan pengalaman Atomic Design serta optimasi Core Web Vitals. Apakah Anda terbuka untuk diskusi peluang senior frontend engineer di tim kami?",
            InquiryStatus::Unread,
        ),
        (
            "Budi Santoso",
            "budi.santoso@example.com",
            Some("Kolaborasi redesign website perusahaan"),
            "Selamat siang, kami sedang merencanakan redesign website perusahaan dan membutuhkan konsultan frontend untuk audit performa serta arsitektur komponen. Boleh kita diskusikan ruang lingkupnya?",
            InquiryStatus::Read,
        ),
        (
            "Maya Putri",
            "maya.putri@example.com",
            Some("Terima kasih atas sesi konsultasi"),
            "Terima kasih atas waktunya kemarin. Insights soal rendering strategy dan pengujian otomatis sangat membantu tim kami. Kami akan menindaklanjuti proposalnya minggu ini.",
            InquiryStatus::Replied,
        ),
    ];

    for (name, email, subject, message, status) in rows {
        create!(Inquiry {
            sender_name: name,
            sender_email: email,
            subject: subject,
            message: message,
            status: status,
        })
        .await?;
    }

    Ok(())
}
