import { router } from '@inertiajs/react';
import type { SharedProps } from '../types';

// rust.yeeet.dev counts views of these pages by people who are not signed in,
// without cookies. Posts, profiles, messages and everything after signing in are
// never reported, and neither is anything of a copy that somebody else hosts.
const PAGES = ['/', '/explore', '/login', '/register'];
const HOST = 'rust.yeeet.dev';
const COUNTER = 'https://app.bloodhog.com/t.js?k=bhp_UGZFq8L7nNOJ5ihkGTFoz6KBP-I8dgN-x6JexyzSOTk';

type Counter = { capture(name: string): void; page(): void };
declare global {
    interface Window {
        bloodhog?: Counter | [string][];
    }
}

let counting = '';

function count(path: string) {
    if (path === counting) return;
    counting = path;
    const counter = window.bloodhog;
    if (!path) {
        // Still loading: with a counter already in place the script stops at once.
        if (Array.isArray(counter)) window.bloodhog = { capture() {}, page() {} };
        return;
    }
    if (counter) {
        if (!Array.isArray(counter)) counter.page();
        return;
    }
    window.bloodhog = [['page']];
    // The script also reports uncaught errors. Those of the other pages stay here.
    for (const type of ['error', 'unhandledrejection']) {
        window.addEventListener(
            type,
            (event) => {
                if (!counting) event.stopImmediatePropagation();
            },
            true,
        );
    }
    const tag = document.createElement('script');
    tag.referrerPolicy = 'no-referrer';
    tag.dataset.manual = '';
    tag.text = `(async u=>{try{await fetch(u,{referrerPolicy:"no-referrer"});await import(u)}catch{}})("${COUNTER}")`;
    document.head.append(tag);
}

export function countVisits() {
    if (typeof window === 'undefined' || window.location.hostname !== HOST) return;
    router.on('navigate', ({ detail: { page } }) => {
        const path = page.url.split(/[?#]/)[0];
        const { auth } = page.props as unknown as Partial<SharedProps>;
        count(auth && !auth.user && PAGES.includes(path) ? path : '');
    });
}
