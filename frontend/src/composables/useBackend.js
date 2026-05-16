// Composable para gerenciar a seleção de backend.
// Permite alternar entre o backend Python (v1) e o backend Rust (v2).
// A URL base de cada backend é configurada via variáveis de ambiente do Vite
// ou resolvida dinamicamente com base na localização atual.

import { ref, computed } from 'vue'

// Backends disponíveis
export const BACKENDS = [
  {
    id: 'python',
    label: 'Python (v1)',
    description: 'FastAPI + Expectimax',
    color: 'blue',
  },
  {
    id: 'rust',
    label: 'Rust (v2)',
    description: 'Axum + Expectimax nativo',
    color: 'orange',
  },
]

// Backend ativo: persiste no localStorage para sobreviver a recargas de página
const _saved = localStorage.getItem('selected_backend') || 'python'
const selectedBackend = ref(_saved)

export function useBackend() {
  // Retorna a URL base do backend atualmente selecionado.
  // Em desenvolvimento (Vite), as requisições passam pelo proxy configurado em vite.config.js.
  // Em produção (Docker/Nginx), o nginx roteia /api e /ws para o backend correto.
  const backendBaseUrl = computed(() => {
    if (selectedBackend.value === 'rust') {
      // Backend Rust: usa prefixo /v2 que o nginx redirecionará para a porta 3302
      return '/v2'
    }
    // Backend Python: usa as rotas padrão (sem prefixo)
    return ''
  })

  // Seleciona um backend e persiste a escolha
  function selectBackend(id) {
    selectedBackend.value = id
    localStorage.setItem('selected_backend', id)
  }

  // Retorna o objeto de metadados do backend ativo
  const activeBackend = computed(() =>
    BACKENDS.find((b) => b.id === selectedBackend.value) || BACKENDS[0]
  )

  // Constrói uma URL de API completa para o backend selecionado
  function apiUrl(path) {
    return `${backendBaseUrl.value}${path}`
  }

  // Constrói uma URL de WebSocket para o backend selecionado
  function wsUrl(path) {
    if (selectedBackend.value === 'rust') {
      const protocol = window.location.protocol === 'https:' ? 'wss' : 'ws'
      // Em produção: conecta diretamente na porta do backend Rust
      if (import.meta.env.PROD) {
        return `${protocol}://${window.location.hostname}:3302${path}`
      }
      // Em desenvolvimento: usa o proxy do Vite com prefixo /v2
      return `${protocol}://${window.location.host}/v2${path}`
    }
    // Backend Python: usa o host atual (proxy ou nginx)
    const protocol = window.location.protocol === 'https:' ? 'wss' : 'ws'
    return `${protocol}://${window.location.host}${path}`
  }

  return {
    selectedBackend,
    activeBackend,
    backendBaseUrl,
    selectBackend,
    apiUrl,
    wsUrl,
    BACKENDS,
  }
}

export { selectedBackend }
