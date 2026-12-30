import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/svelte';

import AdminLayout from '@/components/templates/AdminLayout.svelte';
import AuthLayout from '@/components/templates/AuthLayout.svelte';

interface AdminPageMeta {
    title: string;
    subtitle?: string;
}

const adminPages: Record<string, AdminPageMeta> = {
    'admin/Dashboard': { title: 'Dashboard' },
    'admin/Profile': { title: 'Profil', subtitle: 'Kelola identitas profesional yang tampil di beranda' },
    'admin/certifications/Index': { title: 'Sertifikasi', subtitle: 'Kredensial dan tautan verifikasi' },
    'admin/contacts/Index': { title: 'Kontak', subtitle: 'Kanal kontak portofolio' },
    'admin/educations/Index': { title: 'Pendidikan', subtitle: 'Riwayat pendidikan' },
    'admin/experiences/Index': { title: 'Pengalaman', subtitle: 'Riwayat pengalaman kerja' },
    'admin/inquiries/Index': { title: 'Kotak masuk', subtitle: 'Pesan masuk' },
    'admin/inquiries/Show': { title: 'Detail pesan', subtitle: 'Tindak lanjut pesan masuk' },
    'admin/projects/Index': { title: 'Proyek', subtitle: 'Studi kasus dan bukti karya' },
    'admin/skills/categories/Index': { title: 'Kategori keterampilan', subtitle: 'Pengelompokan tools portofolio' },
    'admin/skills/tools/Index': { title: 'Tools', subtitle: 'Perkakas & teknologi di katalog keterampilan' },
};

function resolveLayout(name: string) {
    if (name.startsWith('admin/')) {
        return [AdminLayout, adminPages[name] ?? { title: 'Administrasi' }];
    }

    if (name.startsWith('auth/')) {
        return AuthLayout;
    }

    return undefined;
}

void createInertiaApp({
    serverHead: true,
    layout: (name) => resolveLayout(name),
    progress: {
        color: '#0b6fc2',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
