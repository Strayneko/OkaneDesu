import { expect, test } from 'vite-plus/test';
import { t } from '@/lib/i18n';

test('fills placeholders and keeps unknown ones for Trans', () => {
    expect(t('accounts.archive_title', { name: 'BCA' })).toBe('Archive BCA?');
    expect(t('auth.login.new_here')).toBe('New to OkaneDesu? {link}');
});

test('picks the plural form from count', () => {
    expect(t('dashboard.review_notice', { count: 1 })).toBe("1 imported email couldn't be recorded automatically.");
    expect(t('dashboard.review_notice', { count: 14 })).toBe("14 imported emails couldn't be recorded automatically.");
    expect(t('transactions.count_all', { count: 1000, total: '1.000' })).toBe('1.000 transactions across all accounts');
});
