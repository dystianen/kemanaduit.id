import { MutationCache, QueryClient } from '@tanstack/vue-query'
import { ApiError } from './client'

export const queryClient: QueryClient = new QueryClient({
  // Almost every write can earn XP or extend the streak: refresh progress after any of them.
  mutationCache: new MutationCache({
    onSuccess: (): Promise<void> => queryClient.invalidateQueries({ queryKey: ['progress'] }),
  }),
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
