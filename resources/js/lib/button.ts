export type ButtonVariant = 'primary' | 'secondary' | 'ghost' | 'ondark' | 'danger' | 'dark';
export type ButtonSize = 'xs' | 'sm' | 'md' | 'lg';

export const buttonVariants: Record<ButtonVariant, string> = {
    primary: 'border border-transparent bg-flag text-navy hover:bg-flagdeep',
    secondary: 'border border-line bg-card text-ink hover:bg-raised',
    ghost: 'border border-transparent bg-transparent text-sub hover:bg-raised hover:text-ink',
    ondark: 'border border-[rgba(243,248,252,0.34)] bg-transparent text-ice hover:border-[rgba(243,248,252,0.55)] hover:bg-navycard',
    danger: 'border border-transparent bg-[#c62828] text-white hover:bg-[#a91f1f]',
    dark: 'border border-transparent bg-navy text-ice hover:bg-navycard',
};

export const buttonSizes: Record<ButtonSize, string> = {
    xs: 'h-7 px-2.5 text-xs',
    sm: 'h-9 px-4 text-[13px] leading-5',
    md: 'h-10 px-4 text-sm',
    lg: 'h-12 px-5 text-[15px]',
};

export function buttonClass(variant: ButtonVariant = 'primary', size: ButtonSize = 'sm', extra = ''): string {
    return `inline-flex items-center justify-center gap-2 rounded-[10px] font-bold transition-[color,background-color,border-color,transform] duration-150 ease-[cubic-bezier(0.22,1,0.36,1)] active:scale-[0.98] disabled:cursor-not-allowed disabled:opacity-60 ${buttonVariants[variant]} ${buttonSizes[size]} ${extra}`;
}
