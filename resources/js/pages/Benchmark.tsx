import { Head, router } from '@inertiajs/react';

type Result = {
    limit: number;
    threads: number;
    primes: number;
    single_ms: number;
    parallel_ms: number;
};

export default function Benchmark({ benchmark }: { benchmark: Result }) {
    const { limit, threads, primes, single_ms, parallel_ms } = benchmark;
    const slowest = Math.max(single_ms, parallel_ms);
    const runs = [
        { label: '1 thread', ms: single_ms, color: 'bg-zinc-400' },
        { label: `${threads} threads`, ms: parallel_ms, color: 'bg-red-600' },
    ];

    return (
        <>
            <Head title="Por que Rust?" />

            <main className="mx-auto flex max-w-2xl flex-col gap-6 p-8">
                <h1 className="text-2xl font-semibold">Por que Rust?</h1>
                <p>
                    Contando os primos até {limit.toLocaleString('pt-BR')}: {primes.toLocaleString('pt-BR')}{' '}
                    encontrados.
                </p>

                {runs.map((run) => (
                    <div key={run.label} className="flex flex-col gap-1">
                        <span>
                            {run.label}: <strong>{run.ms.toFixed(0)} ms</strong>
                        </span>
                        <div className={`h-4 rounded ${run.color}`} style={{ width: `${(run.ms / slowest) * 100}%` }} />
                    </div>
                ))}

                <p className="text-xl">
                    Com todos os núcleos: <strong>{(single_ms / parallel_ms).toFixed(1)}x</strong> mais rápido.
                </p>
                <p className="text-sm text-zinc-500">
                    O compilador só aceita dividir o trabalho entre threads se o acesso aos dados for seguro. Este
                    número compara Rust com Rust, não com PHP.
                </p>

                <button onClick={() => router.reload()} className="rounded bg-red-600 p-2 text-white">
                    Rodar de novo
                </button>
            </main>
        </>
    );
}
