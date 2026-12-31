import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

// Utopia is a polyglot repository. The Vite/React frontend lives under
// resources/, while the rest is Rust, Python, Docker, or the AI-DLC/agent
// tooling with its own formatters and linters. Keep `vp check` scoped away
// from those trees so restoring them does not fail the frontend gate.
const nonFrontendPaths = [
    // Other language stacks and their dependencies/build output.
    'src/**',
    'database/**',
    'migrations/**',
    'compatibility-tests/**',
    'docker/**',
    'target/**',
    '**/.venv/**',
    '**/__pycache__/**',
    '**/.pytest_cache/**',
    '**/.ruff_cache/**',
    '**/.hypothesis/**',
    '**/.schemathesis/**',
    // AI-DLC and editor/agent tooling (shipped framework + workspace state).
    '.aidlc/**',
    'aidlc/**',
    '.opencode/**',
    '.claude/**',
    '.cursor/**',
    '.clinerules/**',
    '.ai-rules/**',
    '.vscode/**',
    '.vendor/**',
    '.cargo/**',
    // Repository automation and the Bun seed scripts (separate toolchain).
    '.github/**',
    'scripts/**',
    'recipes/**',
    'docs/**',
    // Generated/runtime frontend output.
    'node_modules/**',
    'public/build/**',
    'public/hot',
    'bootstrap/ssr/**',
    'storage/**',
    '.vite/**',
    // Root manifests/data that belong to other stacks or are not JS config.
    'Cargo.toml',
    'Cargo.lock',
    'rustfmt.toml',
    'build.rs',
    'Dockerfile',
    'docker-compose.test.yml',
    'openapi.yaml',
    'opencode.json',
    'pnpm-workspace.yaml',
    'pnpm-lock.yaml',
    'justfile',
    '.gitmodules',
    '.env.example',
];

export default defineConfig(({ isSsrBuild }) => ({
    lint: {
        ignorePatterns: ['public/**', ...nonFrontendPaths],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**', ...nonFrontendPaths],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            detectTls: false,
        }),
        inertia(),
        react(),
        tailwindcss(),
    ]),
    ssr: isSsrBuild ? { noExternal: true } : undefined,
    server: {
        host: 'localhost',
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
}));
