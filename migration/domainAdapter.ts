import {
  initialDesignState,
  reduceDesignState,
  resetDesignIdSequence,
} from '../src/store/designStore.tsx'

export type JsonObject = Record<string, unknown>

export function initialState(): JsonObject {
  return initialDesignState() as unknown as JsonObject
}

export function reduceDesignStateJson(
  state: JsonObject,
  action: JsonObject,
  idSeed: number,
): JsonObject {
  resetDesignIdSequence(idSeed)
  return reduceDesignState(
    state as never,
    action as never,
  ) as unknown as JsonObject
}
