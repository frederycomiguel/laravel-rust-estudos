import { Head, router } from '@inertiajs/react';

type Result = {
    task: string;
    php: number;
    go: number;
    rust: number;
    go_parallel: number | null;
    rust_parallel: number | null;
};

const titles: Record<string, string> = {
    primos: 'Primos até 10 milhões',
    mandelbrot: 'Mandelbrot 1600×1200',
    ordenacao: 'Ordenar 5 milhões de números',
};

export default function Comparison({ results }: { results: Result[] }) {
    return (
        <>
            <Head title="PHP x Go x Rust" />

            <main className="mx-auto flex max-w-2xl flex-col gap-8 p-8">
                <h1 className="text-2xl font-semibold">PHP x Go x Rust</h1>

                {results.length === 0 && <p>Sem resultados. Rode ./benchmarks/run.sh no terminal.</p>}

                {results.map((result) => (
                    <Task key={result.task} result={result} />
                ))}

                <p className="text-sm text-zinc-500">
                    Quanto menor a barra, melhor. PHP 8.4 com JIT e Go rodam no Docker; Rust roda direto na máquina.
                    Mede as linguagens, não os frameworks. Para medir de novo, rode ./benchmarks/run.sh e atualize.
                </p>

                <button onClick={() => router.reload()} className="rounded bg-red-600 p-2 text-white">
                    Atualizar resultados
                </button>
            </main>
        </>
    );
}

function Task({ result }: { result: Result }) {
    const bars = [
        { label: 'PHP', ms: result.php, color: 'bg-indigo-500' },
        { label: 'Go', ms: result.go, color: 'bg-cyan-500' },
        { label: 'Rust', ms: result.rust, color: 'bg-red-600' },
        { label: 'Go em paralelo', ms: result.go_parallel, color: 'bg-cyan-300' },
        { label: 'Rust em paralelo', ms: result.rust_parallel, color: 'bg-red-300' },
    ].flatMap((bar) => (bar.ms === null ? [] : [{ ...bar, ms: bar.ms }]));
    const slowest = Math.max(...bars.map((bar) => bar.ms));

    return (
        <section className="flex flex-col gap-2">
            <h2 className="text-lg font-semibold">{titles[result.task] ?? result.task}</h2>

            {bars.map((bar) => (
                <div key={bar.label} className="flex flex-col gap-1">
                    <span>
                        {bar.label}: <strong>{bar.ms.toLocaleString('pt-BR')} ms</strong>
                    </span>
                    <div className={`h-4 rounded ${bar.color}`} style={{ width: `${(bar.ms / slowest) * 100}%` }} />
                </div>
            ))}
        </section>
    );
}
