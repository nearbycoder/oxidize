import { Link } from '@inertiajs/react';
import { Flame } from 'lucide-react';

export default function ErrorPage({ error }: { error: { status: number; message: string } }) {
    return (
        <div className="flex min-h-screen flex-col items-center justify-center bg-[var(--bg)] px-4 text-center">
            <div className="flex h-14 w-14 items-center justify-center rounded-2xl bg-[#F53003]/15 text-[#F53003]">
                <Flame className="h-7 w-7" />
            </div>
            <p className="mt-4 font-mono text-5xl font-black text-[#F53003]">{error.status}</p>
            <h1 className="mt-2 text-xl font-bold">{error.message}</h1>
            <Link
                href="/"
                className="mt-6 rounded-full bg-[#F53003] px-5 py-2 text-sm font-bold text-white hover:bg-[#df2900]"
            >
                Back to Oxidize
            </Link>
        </div>
    );
}
