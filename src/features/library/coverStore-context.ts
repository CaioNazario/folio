import { createContext } from 'react'
import { CoverStore } from './coverStore'

/** Without a provider nothing is kept once nobody shows it. */
export const CoverStoreContext = createContext(new CoverStore(0))
