import * as React from "react";
import * as Lucide from "lucide-react";
export function IconPlaceholder({ lucide, tabler, hugeicons, phosphor, remixicon, ...props }) {
  const Icon = Lucide[lucide];
  if (!Icon) throw new Error(`Missing official Lucide icon: ${lucide}`);
  return <Icon {...props} />;
}
