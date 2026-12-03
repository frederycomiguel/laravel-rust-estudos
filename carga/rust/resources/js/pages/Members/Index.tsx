import { Form, Head } from '@inertiajs/react';

type Member = {
    id: number;
    name: string;
    email: string;
};

export default function Index({ members }: { members: Member[] }) {
    return (
        <>
            <Head title="Membros" />

            <main className="mx-auto flex max-w-xl flex-col gap-8 p-8">
                <h1 className="text-2xl font-semibold">Membros</h1>

                <Form action="/membros" method="post" resetOnSuccess className="flex flex-col gap-3">
                    {({ errors, processing }) => (
                        <>
                            <input name="name" placeholder="Nome" aria-label="Nome" className="rounded border p-2" />
                            {errors.name && <p className="text-sm text-red-600">{errors.name}</p>}

                            <input
                                name="email"
                                placeholder="E-mail"
                                aria-label="E-mail"
                                className="rounded border p-2"
                            />
                            {errors.email && <p className="text-sm text-red-600">{errors.email}</p>}

                            <button
                                disabled={processing}
                                className="rounded bg-red-600 p-2 text-white disabled:opacity-50"
                            >
                                Cadastrar
                            </button>
                        </>
                    )}
                </Form>

                {members.length === 0 ? (
                    <p>Nenhum membro cadastrado.</p>
                ) : (
                    <ul className="divide-y">
                        {members.map((member) => (
                            <li key={member.id} className="py-2">
                                <strong>{member.name}</strong> — {member.email}
                            </li>
                        ))}
                    </ul>
                )}
            </main>
        </>
    );
}
