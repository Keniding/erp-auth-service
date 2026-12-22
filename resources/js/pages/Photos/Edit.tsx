import Form from './Form';

export default function Edit({ photo }: { photo: { id: number; title: string; url: string } }) {
    return <Form photo={photo} />;
}
