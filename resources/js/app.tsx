import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { configureEcho } from '@laravel/echo-react';
import { countVisits } from './lib/visits';

const reverbKey = import.meta.env.VITE_REVERB_APP_KEY as string | undefined;
if (reverbKey && reverbKey.length > 0 && typeof window !== 'undefined') {
    try {
        configureEcho({
            broadcaster: 'reverb',
            namespace: false,
        });
    } catch {
        // Reverb client configuration is optional when BROADCAST_CONNECTION=log.
    }
}

countVisits();

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
