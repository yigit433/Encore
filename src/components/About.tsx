import { useEffect, useState } from "react";
import logo from "../../assets/logo.svg";
import type { IAppInfoService } from "../core/interfaces/IAppInfoService";
import type { ILinkService } from "../core/interfaces/ILinkService";

const REPOSITORY = "https://github.com/yigit433/encore";

const LINKS = [
  { label: "GitHub", url: REPOSITORY },
  { label: "Report an issue", url: `${REPOSITORY}/issues` },
  { label: "License", url: `${REPOSITORY}/blob/main/LICENSE` },
];

interface AboutProps {
  appInfo: IAppInfoService;
  links: ILinkService;
}

export function About({ appInfo, links }: AboutProps) {
  const [version, setVersion] = useState("");

  useEffect(() => {
    appInfo.getVersion().then(setVersion, console.error);
  }, [appInfo]);

  return (
    <main className="about">
      <img src={logo} alt="" />
      <h1>Encore</h1>
      <p className="about-version">{version && `Version ${version}`}</p>
      <p>A lightweight desktop client for YouTube Music</p>
      <nav>
        {LINKS.map(({ label, url }) => (
          <button key={url} onClick={() => void links.open(url).catch(console.error)}>
            {label}
          </button>
        ))}
      </nav>
      <footer>
        <div>© 2026 Yiğit Efe Avcı</div>
        <div>Not affiliated with Google or YouTube</div>
      </footer>
    </main>
  );
}
