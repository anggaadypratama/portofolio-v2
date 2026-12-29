export type DateString = string;

export interface AuthUser {
    id: string;
    name: string;
    email: string;
}

export interface SharedProps {
    name: string;
    auth: {
        user: AuthUser | null;
    };
    flash: {
        toast?: string;
        error?: string;
    };
    errors: Record<string, string | Record<string, string>>;
    [key: string]: unknown;
}

export interface Profile {
    id: string;
    user_id: string;
    headline: string;
    about: string;
    location: string;
    avatar_url: string;
    avatar_path: string | null;
    created_at: string;
    updated_at: string;
    user?: AuthUser;
}

export interface Experience {
    id: string;
    company_name: string;
    role_title: string;
    employment_type: string;
    start_date: DateString;
    end_date: DateString | null;
    description: string;
    created_at: string;
    updated_at: string;
}

export interface Tool {
    id: string;
    category_id: string;
    name: string;
    icon_url: string;
    icon_path: string | null;
    created_at: string;
    updated_at: string;
    category?: SkillCategory;
}

export interface SkillCategory {
    id: string;
    name: string;
    display_order: number;
    created_at: string;
    updated_at: string;
    tools?: Tool[];
}

export interface ProjectLink {
    id: string;
    project_id: string;
    label: string;
    url: string;
}

export interface ProjectImage {
    id: string;
    project_id: string;
    image_url: string;
    image_path: string | null;
    caption: string | null;
    is_cover: boolean;
    display_order: number;
}

export interface Project {
    id: string;
    experience_id: string | null;
    title: string;
    slug: string;
    overview: string;
    description: string;
    start_date: DateString;
    end_date: DateString | null;
    is_featured: boolean;
    created_at: string;
    updated_at: string;
    experience?: Experience | null;
    tools?: Tool[];
    links?: ProjectLink[];
    images?: ProjectImage[];
}

export interface Education {
    id: string;
    institution_name: string;
    degree: string;
    field_of_study: string;
    start_date: DateString;
    end_date: DateString | null;
    gpa: string | null;
    description: string | null;
}

export interface Certification {
    id: string;
    name: string;
    issuing_organization: string;
    issue_date: DateString;
    expiration_date: DateString | null;
    credential_id: string | null;
    credential_url: string | null;
    badge_url: string | null;
    badge_path: string | null;
}

export interface Contact {
    id: string;
    platform: string;
    username: string | null;
    url: string;
    icon_url: string;
    icon_path: string | null;
    is_active: boolean;
    display_order: number;
}

export type InquiryStatus = 'unread' | 'read' | 'replied' | 'archived';

export interface Inquiry {
    id: string;
    sender_name: string;
    sender_email: string;
    subject: string | null;
    message: string;
    status: InquiryStatus;
    created_at: string;
    updated_at: string;
}

export interface DashboardStats {
    experiences: number;
    projects: number;
    featured_projects: number;
    skill_categories: number;
    tools: number;
    educations: number;
    certifications: number;
    contacts: number;
    inquiries: {
        unread: number;
        read: number;
        replied: number;
        archived: number;
    };
}
