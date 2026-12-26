export type ButtonVariant = 'primary' | 'secondary' | 'ghost' | 'danger' | 'dark';
export type ButtonSize = 'xs' | 'sm' | 'md' | 'lg';

export const buttonVariants: Record<ButtonVariant, string> = {
    primary:
        'bg-primary-600 text-white shadow-xs hover:bg-primary-700 focus:ring-primary-300/60 dark:bg-primary-500 dark:hover:bg-primary-600 dark:focus:ring-primary-700',
    secondary:
        'border border-gray-300 bg-white text-gray-800 hover:bg-gray-50 focus:ring-gray-200 dark:border-gray-600 dark:bg-gray-800 dark:text-gray-100 dark:hover:bg-gray-700 dark:focus:ring-gray-700',
    ghost: 'border border-transparent bg-transparent text-gray-700 hover:bg-gray-100 focus:ring-gray-200 dark:text-gray-200 dark:hover:bg-gray-800 dark:focus:ring-gray-700',
    danger: 'bg-red-600 text-white shadow-xs hover:bg-red-700 focus:ring-red-300/60 dark:bg-red-500 dark:hover:bg-red-600 dark:focus:ring-red-800',
    dark: 'bg-gray-900 text-white shadow-xs hover:bg-gray-700 focus:ring-gray-300/60 dark:bg-white dark:text-gray-900 dark:hover:bg-gray-200',
};

export const buttonSizes: Record<ButtonSize, string> = {
    xs: 'px-2.5 py-1.5 text-xs',
    sm: 'px-3.5 py-2 text-sm',
    md: 'px-4 py-2.5 text-sm',
    lg: 'px-5 py-3 text-base',
};

export function buttonClass(variant: ButtonVariant = 'primary', size: ButtonSize = 'sm', extra = ''): string {
    return `inline-flex items-center justify-center gap-2 rounded-lg font-medium transition focus:outline-none focus:ring-4 disabled:cursor-not-allowed disabled:opacity-60 ${buttonVariants[variant]} ${buttonSizes[size]} ${extra}`;
}
