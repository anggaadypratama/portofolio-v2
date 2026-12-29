import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/svelte';

import AdminLayout from '@/components/templates/AdminLayout.svelte';
import AuthLayout from '@/components/templates/AuthLayout.svelte';

interface AdminPageMeta {
    title: string;
    editTitle?: string;
    subtitle?: string;
}

const adminPages: Record<string, AdminPageMeta> = {
    'admin/Dashboard': { title: 'Dashboard' },
    'admin/Profile': { title: 'Profil', subtitle: 'Kelola identitas profesional yang tampil di beranda' },
    'admin/certifications/Index': { title: 'Sertifikasi', subtitle: 'Kredensial dan tautan verifikasi' },
    'admin/certifications/Form': {
        title: 'Tambah sertifikasi',
        editTitle: 'Edit sertifikasi',
        subtitle: 'Kredensial profesional',
    },
    'admin/contacts/Index': { title: 'Kontak', subtitle: 'Kanal kontak portofolio' },
    'admin/contacts/Form': {
        title: 'Tambah kontak',
        editTitle: 'Edit kontak',
        subtitle: 'Kanal kontak dan ikon RustFS',
    },
    'admin/educations/Index': { title: 'Pendidikan', subtitle: 'Riwayat pendidikan' },
    'admin/educations/Form': {
        title: 'Tambah pendidikan',
        editTitle: 'Edit pendidikan',
        subtitle: 'Riwayat pendidikan',
    },
    'admin/experiences/Index': { title: 'Pengalaman', subtitle: 'Riwayat pengalaman kerja' },
    'admin/experiences/Form': {
        title: 'Tambah pengalaman',
        editTitle: 'Edit pengalaman',
        subtitle: 'Pengalaman kerja yang tampil di beranda',
    },
    'admin/inquiries/Index': { title: 'Kotak masuk', subtitle: 'Pesan masuk' },
    'admin/inquiries/Show': { title: 'Detail pesan', subtitle: 'Tindak lanjut pesan masuk' },
    'admin/projects/Index': { title: 'Proyek', subtitle: 'Studi kasus dan bukti karya' },
    'admin/projects/Form': {
        title: 'Tambah proyek',
        editTitle: 'Edit proyek',
        subtitle: 'Proyek, tools, tautan, dan gambar',
    },
    'admin/skills/categories/Index': { title: 'Kategori keterampilan', subtitle: 'Pengelompokan tools portofolio' },
    'admin/skills/categories/Form': {
        title: 'Tambah kategori',
        editTitle: 'Edit kategori',
        subtitle: 'Kategori keterampilan',
    },
    'admin/skills/tools/Index': { title: 'Tools', subtitle: 'Perkakas & teknologi di katalog keterampilan' },
    'admin/skills/tools/Form': { title: 'Tambah tool', editTitle: 'Edit tool', subtitle: 'Katalog keterampilan' },
};

function resolveLayout(name: string, url: string) {
    if (name.startsWith('admin/')) {
        const { editTitle, ...meta } = adminPages[name] ?? { title: 'Administrasi' };
        const isEdit = url.split('?')[0].endsWith('/edit');
        return [AdminLayout, editTitle && isEdit ? { ...meta, title: editTitle } : meta];
    }

    if (name.startsWith('auth/')) {
        return AuthLayout;
    }

    return undefined;
}

void createInertiaApp({
    serverHead: true,
    layout: (name, page) => resolveLayout(name, page.url),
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
