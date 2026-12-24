import { QueryClient } from '@tanstack/vue-query'
import { ApiError } from './client'

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 30_000,
      // Retry only transient failures (network / 5xx), at most twice.
      retry: (count, err) =>
        count < 2 && !(err instanceof ApiError && err.status > 0 && err.status < 500),
    },
    mutations: { retry: false },
  },
})
