import { useEffect, useState } from "react";
import type { IAppInfoService } from "../core/interfaces/IAppInfoService";

interface AppProps {
  appInfo: IAppInfoService;
}

export function App({ appInfo }: AppProps) {
  const [version, setVersion] = useState("");

  useEffect(() => {
    appInfo.getVersion().then(setVersion, console.error);
  }, [appInfo]);

  return (
    <main>
      <h1>Encore</h1>
      <p>{version && `v${version}`}</p>
    </main>
  );
}
