import { useState, type ReactNode } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { IconLock, IconSettings, IconWork } from "@/components/icons";
import pinLlmLogo from "@/assets/pinllm-logo.png";

interface Slide {
  icon: ReactNode;
  title: string;
  body: ReactNode;
}

const SLIDES: Slide[] = [
  {
    icon: <img className="picker-logo" src={pinLlmLogo} alt="" aria-hidden="true" />,
    title: "Bienvenue dans PinLLM",
    body: (
      <>
        <p>
          Un agent IA de bureau <strong>BYOK</strong> (bring your own key) : ta propre clé API, chez le
          fournisseur de ton choix : OpenAI, Anthropic, Google, Mistral, TokRouter ou Ollama en local.
        </p>
        <p>
          Tes appels vont au fournisseur sélectionné. Avec TokRouter, les requêtes transitent par son service
          de routing avant d&apos;atteindre le modèle choisi.
        </p>
      </>
    ),
  },
  {
    icon: <IconWork width={24} height={24} />,
    title: "Deux modes",
    body: (
      <>
        <p>
          <strong>Chat</strong> — question/réponse simple, aucun outil, aucun fichier lu ni modifié. Rapide et
          économe.
        </p>
        <p>
          <strong>Work</strong> — boucle agentique complète dans un dossier de travail que tu choisis :
          lecture de fichiers automatique, écriture et commandes shell soumises à confirmation.
        </p>
      </>
    ),
  },
  {
    icon: <IconLock width={24} height={24} />,
    title: "Sécurité par défaut",
    body: (
      <>
        <p>
          En mode Work, chaque création/modification de fichier ou commande shell t'est présentée avant d'être
          exécutée — tu peux toujours refuser.
        </p>
        <p>
          L'agent reste confiné au dossier de travail choisi, jamais au-delà. Un « mode automatique »
          optionnel (Paramètres &gt; Agent) permet de lever ces confirmations si tu le décides explicitement.
        </p>
        <p>Tes clés API sont stockées dans le trousseau natif de l'OS, jamais dans un fichier en clair.</p>
      </>
    ),
  },
  {
    icon: <IconSettings width={24} height={24} />,
    title: "Prêt à commencer",
    body: (
      <>
        <p>
          Ajoute ta clé API dans <strong>Paramètres &gt; Fournisseurs</strong> — plusieurs fournisseurs
          (Google, Mistral, Groq…) ont un vrai quota gratuit permanent, sans carte bancaire.
        </p>
        <p>Tu pourras revoir cette présentation à tout moment depuis Paramètres &gt; Général.</p>
      </>
    ),
  },
];

export default function OnboardingTour() {
  const settings = usePinLLMStore((s) => s.settings);
  const setSettings = usePinLLMStore((s) => s.setSettings);
  const [step, setStep] = useState(0);
  const isLast = step === SLIDES.length - 1;
  const slide = SLIDES[step];

  function finish() {
    const next = { ...settings, onboardingSeen: true };
    setSettings(next);
    void api.saveSettings(next).catch(() => {});
  }

  return (
    <div className="workspace-picker onboarding-tour">
      <div className="picker-icon">{slide.icon}</div>
      <h1>{slide.title}</h1>
      <div className="onboarding-body">{slide.body}</div>

      <div className="onboarding-dots">
        {SLIDES.map((_, i) => (
          <span key={i} className={`onboarding-dot ${i === step ? "active" : ""}`} />
        ))}
      </div>

      <div className="onboarding-nav">
        <button className="btn btn-ghost" onClick={finish}>
          Passer
        </button>
        <div className="onboarding-nav-right">
          {step > 0 && (
            <button className="btn" onClick={() => setStep((s) => s - 1)}>
              Précédent
            </button>
          )}
          <button className="btn btn-primary" onClick={() => (isLast ? finish() : setStep((s) => s + 1))}>
            {isLast ? "Commencer" : "Suivant"}
          </button>
        </div>
      </div>
    </div>
  );
}
