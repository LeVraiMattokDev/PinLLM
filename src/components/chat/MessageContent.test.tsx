import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import MessageContent from "./MessageContent";

describe("MessageContent", () => {
  it("rend les titres, listes, tableaux, liens et blocs de code sans HTML brut", () => {
    render(
      <div className="message">
        <MessageContent
          content={
            "## Résultat\n\n- un\n- deux\n\n| Nom | Valeur |\n| --- | --- |\n| test | 42 |\n\n[Documentation](https://example.com)\n\n```ts\nconst ok = true;\n```\n<script>alert(1)</script>"
          }
        />
      </div>
    );
    expect(screen.getByRole("heading", { name: "Résultat" })).toBeInTheDocument();
    expect(screen.getAllByRole("listitem")).toHaveLength(2);
    expect(screen.getByRole("table")).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Documentation" })).toHaveAttribute(
      "href",
      "https://example.com"
    );
    expect(screen.getByText("const ok = true;")).toBeInTheDocument();
    expect(document.querySelector("script")).toBeNull();
    expect(screen.getByText("<script>alert(1)</script>")).toBeInTheDocument();
  });
});
