//! Frozen at the last release and the last installed suite on this branch.
//! Each digest covers a complete LF template. The lengths delimit the literal
//! bytes before each command substitution, in order.

pub(super) struct Template {
    pub(super) sha256: &'static str,
    pub(super) literals: &'static [usize],
}

#[rustfmt::skip]
pub(super) const FILES: &[(&str, &[Template])] = &[
    (".claude/agents/knowledge-architect-adversarial-reviewer.md", &[
        Template { sha256: "cf23e61dcd1b67fef984dfec18f093cfdf7ad5f4e286c2368c6374ae0dd9b8c6", literals: &[] },
    ]),
    (".claude/agents/knowledge-architect-agent-text-reviewer.md", &[
        Template { sha256: "7839dacdaa138bbed92062fd023e710b62559f20a675e0de15694c41529fffb4", literals: &[19264] },
    ]),
    (".claude/agents/knowledge-architect-code-claims-reviewer.md", &[
        Template { sha256: "3d84126c68d97a5a1b22633e86d3e004d884ff4902b00a15d4351bae86f32c70", literals: &[] },
    ]),
    (".claude/agents/knowledge-architect-code-shape-reviewer.md", &[
        Template { sha256: "53dda150e6c3aed7772251649ec28521b2577eaf75f9230bc775cceb045ee07f", literals: &[] },
    ]),
    (".claude/agents/knowledge-architect-code-split-scout.md", &[
        Template { sha256: "4333a937303f2e47e4cf8e168c9dba213c3a4dacdb0f6292717201b9ab060341", literals: &[] },
    ]),
    (".claude/agents/knowledge-architect-cold-implementer-reviewer.md", &[
        Template { sha256: "7bfec2e9ebe99a0bf6e31582b093bc35b0611b3071a6fb51a6a33b1f95751dc2", literals: &[] },
    ]),
    (".claude/agents/knowledge-architect-decision-record-reviewer.md", &[
        Template { sha256: "d077e5d4a937e75118becf9da953fb18ea9ed9a67e9b9b1a6998a7363385b159", literals: &[3778, 15701, 886, 4958, 2102, 4977, 668, 3248, 4426] },
    ]),
    (".claude/agents/knowledge-architect-design-conformance-reviewer.md", &[
        Template { sha256: "1fcd8f07ef4cc401fa62c905c96088079b4e415eb946d000720e0b8527c8398a", literals: &[2921, 9, 11, 14, 81, 742, 36, 507, 121, 276, 29, 131] },
    ]),
    (".claude/agents/knowledge-architect-design-record-auditor.md", &[
        Template { sha256: "0197e1e4aa38b6b4dc4ef482afc85f4b87f784a62b8b96a0f4a43929ba8171bd", literals: &[20467, 886, 4958, 2102, 4977, 668, 3248, 6738, 4315, 147, 1532, 6979] },
    ]),
    (".claude/agents/knowledge-architect-goal-reviewer.md", &[
        Template { sha256: "7aff4fdaa7eef010caa6bcc486e7e953d030deec697e591fce8915928a00729a", literals: &[1693, 9] },
    ]),
    (".claude/agents/knowledge-architect-record-searcher.md", &[
        Template { sha256: "28da80e938150aaa705afdec2571c2e53ba7f264cd1848c701bb2bc423112add", literals: &[113, 4550, 232, 3750] },
        Template { sha256: "ae98dca71d4597ea03ff8597ecfdfa1ad04ab58a5ba5c9e0afd2b1638d9076a2", literals: &[150, 4811, 232, 3808] },
    ]),
    (".claude/agents/knowledge-architect-routing-reviewer.md", &[
        Template { sha256: "36f74e00c7ef362eed0be2efc4144d2555b6dd776ae472dd65aebe63203f68db", literals: &[1547, 5181] },
    ]),
    (".claude/agents/knowledge-architect-seed-reviewer.md", &[
        Template { sha256: "d8739889e31ce738d0310f20369e79c3181670b5483c25657e47b066884d4269", literals: &[87, 266] },
    ]),
    (".claude/agents/knowledge-architect-spec-first-reviewer.md", &[
        Template { sha256: "b255899f94565f68f4f4434804f704ada4c89b5cb0b16531be4b81aa63b4366f", literals: &[] },
    ]),
    (".claude/agents/knowledge-architect-standing-state-reviewer.md", &[
        Template { sha256: "769c428b14701c73035a6fa921bb3ba19070e7ce74fe21257823051ec62115ae", literals: &[2081, 7, 8, 1427, 4335] },
    ]),
    (".claude/agents/knowledge-architect-transcript-reviewer.md", &[
        Template { sha256: "b30ea1ed4e10f0f13cdce4d26213eeded1bf063e937c7e63c3af29de26e8770f", literals: &[2593, 451] },
        Template { sha256: "00f15d6d0a9e98bf0182e0dfa3c86e78ffcd33220a158fbaf775b1499307265e", literals: &[2593, 607] },
    ]),
    (".claude/agents/knowledge-architect-tripwire-auditor.md", &[
        Template { sha256: "6331f9ce687aca4d282bd81ba812ae01580fced4635a85214929c435ded6ec2a", literals: &[14320, 235, 100, 42, 157, 4438] },
    ]),
    (".claude/agents/knowledge-architect-workflow-auditor.md", &[
        Template { sha256: "1c9e5435d762136240f6faad730b606e6007c8d8a625f1af81b33af00affc40f", literals: &[3819, 117, 278, 37, 7536, 3155, 6635, 1264] },
    ]),
    (".claude/knowledge-architect/PRIMER.md", &[
        Template { sha256: "e89f92994713e8bf3eb53fa4bace99dfa0dbc0f6479e4efec197a4b257c51271", literals: &[129, 11333, 1228, 11, 18, 452, 9526, 5157, 70, 14, 69, 632, 320, 344, 25, 49, 63, 240, 13554, 2688, 367, 1007, 821, 6001, 833, 2457] },
        Template { sha256: "2db69cb187424f8520e3cc0d4bc2d8ae349bcaf7d1dd1bff1b84c594d05cf3f0", literals: &[129, 11333, 1228, 11, 18, 452, 9526, 5157, 70, 14, 69, 632, 320, 344, 25, 49, 63, 82, 208, 13541, 2708, 395, 1011, 821, 6001, 833, 2457] },
        Template { sha256: "6f07aeb248632dc9eabd15ccef33f9aed8eab0372b0c2a5706bf8da067b1f3c4", literals: &[129, 11333, 1228, 11, 18, 452, 9526, 5157, 70, 14, 69, 632, 320, 344, 25, 49, 63, 82, 208, 13541, 2706, 395, 1011, 821, 6001, 833, 2457] },
    ]),
    (".claude/skills/knowledge-architect-agent-configuration/SKILL.md", &[
        Template { sha256: "7b9c6a06419645530574b515f3a3a23faade9efb59df0be06fc431cccb7bdfcc", literals: &[1188, 18209, 905, 4251, 6774, 526] },
    ]),
    (".claude/skills/knowledge-architect-bounded-work/SKILL.md", &[
        Template { sha256: "d5e62f6a63b8b777cd30e46150f1dd5da84370e813c3da19e728a9cd96a95979", literals: &[] },
    ]),
    (".claude/skills/knowledge-architect-component-creation/SKILL.md", &[
        Template { sha256: "506636c8c0f82421562f34b574c530876b4139536192f1b820dc51ebfa46c524", literals: &[10637] },
    ]),
    (".claude/skills/knowledge-architect-decision-recording/SKILL.md", &[
        Template { sha256: "d05a291be4a840e65bfa0fb88faf73f7f0940e12aa23b8d9b6d614df572696c9", literals: &[23368, 10606, 886, 4958, 2118, 5532, 668, 4961, 8933, 975] },
    ]),
    (".claude/skills/knowledge-architect-design/SKILL.md", &[
        Template { sha256: "dd992bc65aa4c181aba2190933f7ea3840fb78264f706d98bf3bccc568a8dd36", literals: &[10694, 35702, 923, 1778, 1237, 1770, 1280] },
        Template { sha256: "da093d628a9c12ece414a020f2e6380a42ab531b0238f40c3fa26f52549fae38", literals: &[10694, 35702, 923, 1778, 1237, 1770, 1280, 81] },
    ]),
    (".claude/skills/knowledge-architect-development/SKILL.md", &[
        Template { sha256: "3577d7ac80a26b8e36fb1cc35650942c55f134de38c39f8ce274d337883071a4", literals: &[24486] },
    ]),
    (".claude/skills/knowledge-architect-goal-setting/SKILL.md", &[
        Template { sha256: "e6f1504f06cab8bb774232c7ea7ba016a528f5b4570d39d07427b2e5e222a218", literals: &[15845] },
    ]),
    (".claude/skills/knowledge-architect-issue-tracking/SKILL.md", &[
        Template { sha256: "f4a5e38b0b94ac991247c1bedac8e6d4cc74e3fccbcbcc8e15d5538762bdcadf", literals: &[1707, 692, 67, 76, 83, 64, 78, 87, 83, 146, 723, 14, 72, 542, 1490, 3336, 161, 190, 80, 283, 16, 184, 14620, 294, 1190, 171] },
        Template { sha256: "5e55e40b40d0ffaa3c6c973df5100521e022919ef7bd3764c81923f99da8870c", literals: &[1707, 692, 67, 76, 83, 64, 78, 87, 83, 80, 142, 723, 14, 72, 64, 104, 608, 817, 241, 1470, 3336, 161, 190, 80, 283, 16, 184, 14620, 294, 1190, 171] },
    ]),
    (".claude/skills/knowledge-architect-plan-execution/SKILL.md", &[
        Template { sha256: "18e8a2fd263a5c78144a55a5defabcdd87430cb21b9c3151cf7bf42b605cf852", literals: &[6771, 38, 151, 74, 4276, 923, 1778, 1237, 1770, 2516, 13057, 2459, 757, 10764, 2755] },
    ]),
    (".claude/skills/knowledge-architect-planning/SKILL.md", &[
        Template { sha256: "9d027c8d3c572d729860b4e746a7a6ef16d3534f5bfefe87ffbc43383745ea24", literals: &[8347, 978, 3869, 38, 151, 74, 2629, 1739, 9630, 1854, 11399, 62, 1543, 618, 321, 5430, 2459, 757, 2768, 7602] },
        Template { sha256: "c6b18bf4c5076575f0c493850a1c96fcffcac6c886e4e0188d1e9db015001976", literals: &[8347, 978, 3869, 38, 151, 74, 2629, 1739, 9630, 1854, 11399, 62, 1543, 618, 321, 5673, 2459, 757, 2768, 7602] },
    ]),
    (".claude/skills/knowledge-architect-project-audit/SKILL.md", &[
        Template { sha256: "c7223ad0e6d9d0cd285a3ce89ecde89c9808241622c4358c170926688b87ef27", literals: &[6100, 84, 19536, 8598, 749] },
    ]),
    (".claude/skills/knowledge-architect-retrospective-intake/SKILL.md", &[
        Template { sha256: "c1f48ce0fcd559a64b2b4f5f1e38b10e822c5e01e9268bee3bcc6888d6432366", literals: &[7015, 923, 1778, 1237, 1770, 2246, 23180] },
    ]),
    (".claude/skills/knowledge-architect-retrospective/SKILL.md", &[
        Template { sha256: "3f68ce752d90bd60a02318ce3b2821c229a54387280b50fc0912bc912a93e19b", literals: &[] },
        Template { sha256: "38d0ce39a874f440e691ac913c79add71b9be48d00ccf957701d7b744412a879", literals: &[] },
    ]),
    (".claude/skills/knowledge-architect-review/SKILL.md", &[
        Template { sha256: "9aafce81fc4c075dc3bb1535625261ef5a61690c51b811814664db7eaa710794", literals: &[5742, 2446, 782, 3650, 1798, 571, 22, 6780] },
        Template { sha256: "4b8c2466001062395e4c5b66aad74ca87b75c8f95d3697d622a55186199e888f", literals: &[5742, 2446, 782, 3808, 2087, 571, 22, 6780] },
    ]),
    (".claude/skills/knowledge-architect-setup/SKILL.md", &[
        Template { sha256: "bbd636b830cb536bd0ebc19f2f6533e63428589de57b49c1244104d5f388c224", literals: &[885, 1315, 1487, 1358, 210, 98, 407, 5672, 2652, 1155, 458, 5590, 3918, 725] },
        Template { sha256: "400422b66e70006c410f373894692798d158af0634ba0e17f1ece3d5d15852f5", literals: &[885, 1315, 1487, 1358, 210, 98, 407, 5730, 2652, 1155, 458, 5590, 3918, 725] },
        Template { sha256: "fd206c8e3555838c53cf366d2ff1d7d3bd84a88bbaaadbf1ef0ca985fecee449", literals: &[885, 1315, 1487, 1358, 210, 98, 407, 5728, 2652, 1155, 458, 5590, 3918, 725] },
    ]),
    (".claude/workflows/knowledge-architect-agentic-workflow-audit.js", &[
        Template { sha256: "be7e8a2e947c34b3910f58630009bd2b505dfb3ed7bcd94f818562a29a5aa647", literals: &[2326, 651, 5449, 86] },
    ]),
    (".claude/workflows/knowledge-architect-design-record-audit.js", &[
        Template { sha256: "87f8664ed988600b0709f2a4e45d5d7e719cd929463e009c95359ae88bc7f029", literals: &[3149, 654, 6790, 77, 5888, 684, 86, 12006] },
    ]),
    (".claude/workflows/knowledge-architect-record-search.js", &[
        Template { sha256: "1bff1689bcdaaacdee688c898a3b1ec863907c6b5ed16806e2579a69327e258d", literals: &[336, 157, 1646] },
    ]),
    (".claude/workflows/knowledge-architect-tripwire-audit.js", &[
        Template { sha256: "29ff8e112b006a7b62dc5bbf1305eba57bae48044e306a64f0a2c2c72c7d4732", literals: &[3030, 654, 6886, 425, 77, 5735, 581, 264, 10900] },
    ]),
];
