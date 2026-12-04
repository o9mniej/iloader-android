import React, {
  createContext,
  useContext,
  useState,
  useEffect,
  useCallback,
  useMemo,
} from "react";
import { load, Store } from "@tauri-apps/plugin-store";

export const StoreContext = createContext<{
  storeValues: { [key: string]: any };
  setStoreValue: (key: string, value: any) => void;
  store: Store | null;
  storeInitialized: boolean;
}>({
  storeValues: {},
  setStoreValue: () => {},
  store: null,
  storeInitialized: false,
});

export const StoreProvider: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => {
  const [storeValues, setStoreValues] = useState<{ [key: string]: any }>({});
  const [store, setStore] = useState<Store | null>(null);
  const [storeInitialized, setStoreInitialized] = useState(false);

  useEffect(() => {
    let active = true;
    const initializeStore = async () => {
      try {
        const storeInstance = await load("preferences.json");
        const keys = await storeInstance.keys();
        const values: { [key: string]: any } = {};
        for (const key of keys) {
          values[key] = await storeInstance.get(key);
        }
        if (!active) return;
        setStore(storeInstance);
        setStoreValues(values);
      } catch (error) {
        // Storage is optional for first launch. Never keep the entire app
        // hidden because a platform store backend is unavailable.
        console.error("Unable to initialize preferences store:", error);
      } finally {
        if (active) setStoreInitialized(true);
      }
    };

    initializeStore();
    return () => {
      active = false;
    };
  }, []);

  const setStoreValue = useCallback(
    async (key: string, value: any) => {
      setStoreValues((prevValues) => ({ ...prevValues, [key]: value }));
      if (!store) {
        console.warn("Preferences store unavailable; value is session-only:", key);
        return;
      }
      try {
        await store.set(key, value);
        await store.save();
      } catch (error) {
        console.error("Unable to persist preference:", key, error);
      }
    },
    [store]
  );

  const contextValue = useMemo(
    () => ({ storeValues, setStoreValue, store, storeInitialized }),
    [storeValues, setStoreValue, store, storeInitialized]
  );

  // Render the app immediately. Preferences hydrate when the store is ready.
  return (
    <StoreContext.Provider value={contextValue}>
      {children}
    </StoreContext.Provider>
  );
};

export const useStore = <T,>(
  key: string,
  initialValue: T
): [T, (value: T | ((oldValue: T) => T)) => void, boolean] => {
  const { storeValues, setStoreValue, storeInitialized } =
    useContext(StoreContext);
  const [value, setValue] = useState<T>(storeValues[key] ?? initialValue);

  useEffect(() => {
    if (storeValues[key] !== undefined && storeValues[key] !== value) {
      setValue(storeValues[key]);
    }
  }, [storeValues, key, value]);

  const setStoredValue = useCallback(
    (newValue: T | ((oldValue: T) => T)) => {
      const valueToStore =
        typeof newValue === "function"
          ? (newValue as (oldValue: T) => T)(value)
          : newValue;
      setValue(valueToStore);
      void setStoreValue(key, valueToStore);
    },
    [key, setStoreValue, value]
  );

  return [value, setStoredValue, storeInitialized];
};
