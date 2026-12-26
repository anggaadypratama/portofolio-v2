const monthYear = new Intl.DateTimeFormat('id-ID', { month: 'short', year: 'numeric', timeZone: 'UTC' });
const fullDate = new Intl.DateTimeFormat('id-ID', {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
    timeZone: 'UTC',
});
const dateTime = new Intl.DateTimeFormat('id-ID', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    timeZone: 'Asia/Jakarta',
});

function parseDate(value: string): Date {
    const iso = value.length === 10 ? `${value}T00:00:00Z` : value;
    return new Date(iso);
}

export function formatMonthYear(value: string | null | undefined, fallback = 'Sekarang'): string {
    if (!value) return fallback;
    const date = parseDate(value);
    return Number.isNaN(date.getTime()) ? value : monthYear.format(date);
}

export function formatFullDate(value: string | null | undefined, fallback = '—'): string {
    if (!value) return fallback;
    const date = parseDate(value);
    return Number.isNaN(date.getTime()) ? value : fullDate.format(date);
}

export function formatDateTime(value: string | null | undefined): string {
    if (!value) return '—';
    const date = new Date(value);
    return Number.isNaN(date.getTime()) ? value : dateTime.format(date);
}

export function formatRange(start: string, end: string | null | undefined): string {
    const from = formatMonthYear(start);
    const to = end ? formatMonthYear(end) : 'Sekarang';
    return `${from} — ${to}`;
}

export function dateInput(value: string | null | undefined): string {
    if (!value) return '';
    return value.slice(0, 10);
}

export function initials(name: string | null | undefined): string {
    if (!name) return '?';
    return name
        .trim()
        .split(/\s+/)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase() ?? '')
        .join('');
}

export function yearsOfExperience(experiences: { start_date: string; employment_type?: string }[]): number {
    const professional = experiences.filter((item) => !/magang|intern/i.test(item.employment_type ?? ''));
    const relevant = professional.length ? professional : experiences;
    if (!relevant.length) return 0;
    const earliest = relevant.reduce(
        (min, item) => (item.start_date < min ? item.start_date : min),
        relevant[0].start_date,
    );
    const start = parseDate(earliest);
    if (Number.isNaN(start.getTime())) return 0;
    const years = (Date.now() - start.getTime()) / (1000 * 60 * 60 * 24 * 365.25);
    return Math.max(1, Math.floor(years));
}

export function slugify(value: string): string {
    return value
        .toLowerCase()
        .normalize('NFKD')
        .replace(/[^a-z0-9\s-]/g, '')
        .trim()
        .replace(/[\s_-]+/g, '-')
        .replace(/^-+|-+$/g, '');
}

export function statusLabel(status: string): string {
    switch (status) {
        case 'unread':
            return 'Belum dibaca';
        case 'read':
            return 'Sudah dibaca';
        case 'replied':
            return 'Sudah dibalas';
        case 'archived':
            return 'Diarsipkan';
        default:
            return status;
    }
}
