//! Authoritative contents list for aristotle1. Depth 0 is one of the ten
//! books, depth 1 a traditional chapter. `bekker` is the line the chapter's
//! first word stands on.

pub struct FlatEntry {
    pub bekker: &'static str,
    pub depth: u16,
    pub label: &'static str,
}

pub const TOC: &[FlatEntry] = &[
    FlatEntry {
        bekker: "1094a1",
        depth: 0,
        label: "Book I",
    },
    FlatEntry {
        bekker: "1094a1",
        depth: 1,
        label: "1. Every Craft and Inquiry Aims at Some Good",
    },
    FlatEntry {
        bekker: "1094a18",
        depth: 1,
        label: "2. The Highest Good Belongs to Politics",
    },
    FlatEntry {
        bekker: "1094b11",
        depth: 1,
        label: "3. How Exact the Inquiry Can Be",
    },
    FlatEntry {
        bekker: "1095a14",
        depth: 1,
        label: "4. What People Say Happiness Is",
    },
    FlatEntry {
        bekker: "1095b14",
        depth: 1,
        label: "5. Three Lives: Pleasure, Politics, Contemplation",
    },
    FlatEntry {
        bekker: "1096a11",
        depth: 1,
        label: "6. Against a Universal Good",
    },
    FlatEntry {
        bekker: "1097a15",
        depth: 1,
        label: "7. The Complete Good and the Human Function",
    },
    FlatEntry {
        bekker: "1098b9",
        depth: 1,
        label: "8. The Account Tested against Common Opinion",
    },
    FlatEntry {
        bekker: "1099b9",
        depth: 1,
        label: "9. Is Happiness Learned, Given or a Matter of Luck?",
    },
    FlatEntry {
        bekker: "1100a10",
        depth: 1,
        label: "10. Must We Wait to See the End?",
    },
    FlatEntry {
        bekker: "1101a22",
        depth: 1,
        label: "11. Whether the Fortunes of Descendants Touch the Dead",
    },
    FlatEntry {
        bekker: "1101b10",
        depth: 1,
        label: "12. Happiness Is Honoured, Not Praised",
    },
    FlatEntry {
        bekker: "1102a5",
        depth: 1,
        label: "13. The Parts of the Soul and the Two Kinds of Virtue",
    },
    FlatEntry {
        bekker: "1103a14",
        depth: 0,
        label: "Book II",
    },
    FlatEntry {
        bekker: "1103a14",
        depth: 1,
        label: "1. Virtue of Character Comes from Habit",
    },
    FlatEntry {
        bekker: "1103b26",
        depth: 1,
        label: "2. Excess and Deficiency Destroy It",
    },
    FlatEntry {
        bekker: "1104b3",
        depth: 1,
        label: "3. Pleasure and Pain as Signs of Character",
    },
    FlatEntry {
        bekker: "1105a17",
        depth: 1,
        label: "4. Doing Just Acts and Being Just",
    },
    FlatEntry {
        bekker: "1105b19",
        depth: 1,
        label: "5. Virtue Is a State",
    },
    FlatEntry {
        bekker: "1106a14",
        depth: 1,
        label: "6. Virtue Is a Mean",
    },
    FlatEntry {
        bekker: "1107a28",
        depth: 1,
        label: "7. The Particular Virtues in Outline",
    },
    FlatEntry {
        bekker: "1108b11",
        depth: 1,
        label: "8. How the Extremes Oppose the Mean and Each Other",
    },
    FlatEntry {
        bekker: "1109a20",
        depth: 1,
        label: "9. How to Hit the Mean",
    },
    FlatEntry {
        bekker: "1109b30",
        depth: 0,
        label: "Book III",
    },
    FlatEntry {
        bekker: "1109b30",
        depth: 1,
        label: "1. The Voluntary and the Involuntary",
    },
    FlatEntry {
        bekker: "1111b4",
        depth: 1,
        label: "2. Decision",
    },
    FlatEntry {
        bekker: "1112a18",
        depth: 1,
        label: "3. Deliberation",
    },
    FlatEntry {
        bekker: "1113a15",
        depth: 1,
        label: "4. Wish and Its Object",
    },
    FlatEntry {
        bekker: "1113b3",
        depth: 1,
        label: "5. Virtue and Vice Are Up to Us",
    },
    FlatEntry {
        bekker: "1115a6",
        depth: 1,
        label: "6. Courage and the Fear of Death",
    },
    FlatEntry {
        bekker: "1115b7",
        depth: 1,
        label: "7. The Brave, the Rash and the Cowardly",
    },
    FlatEntry {
        bekker: "1116a15",
        depth: 1,
        label: "8. Five States That Resemble Courage",
    },
    FlatEntry {
        bekker: "1117a29",
        depth: 1,
        label: "9. Courage, Pain and Pleasure",
    },
    FlatEntry {
        bekker: "1117b23",
        depth: 1,
        label: "10. Moderation and the Pleasures of Touch",
    },
    FlatEntry {
        bekker: "1118b8",
        depth: 1,
        label: "11. Common and Peculiar Appetites",
    },
    FlatEntry {
        bekker: "1119a21",
        depth: 1,
        label: "12. Self-Indulgence Is More Voluntary than Cowardice",
    },
    FlatEntry {
        bekker: "1119b22",
        depth: 0,
        label: "Book IV",
    },
    FlatEntry {
        bekker: "1119b22",
        depth: 1,
        label: "1. Generosity",
    },
    FlatEntry {
        bekker: "1122a18",
        depth: 1,
        label: "2. Magnificence",
    },
    FlatEntry {
        bekker: "1123a34",
        depth: 1,
        label: "3. Greatness of Soul",
    },
    FlatEntry {
        bekker: "1125b1",
        depth: 1,
        label: "4. The Nameless Virtue Concerned with Small Honours",
    },
    FlatEntry {
        bekker: "1125b26",
        depth: 1,
        label: "5. Mildness",
    },
    FlatEntry {
        bekker: "1126b11",
        depth: 1,
        label: "6. The Nameless Virtue Resembling Friendship",
    },
    FlatEntry {
        bekker: "1127a13",
        depth: 1,
        label: "7. Truthfulness about Oneself",
    },
    FlatEntry {
        bekker: "1127b33",
        depth: 1,
        label: "8. Wit",
    },
    FlatEntry {
        bekker: "1128b10",
        depth: 1,
        label: "9. Shame",
    },
    FlatEntry {
        bekker: "1129a3",
        depth: 0,
        label: "Book V",
    },
    FlatEntry {
        bekker: "1129a3",
        depth: 1,
        label: "1. Justice as the Whole of Virtue",
    },
    FlatEntry {
        bekker: "1130a14",
        depth: 1,
        label: "2. Justice as a Part of Virtue",
    },
    FlatEntry {
        bekker: "1131a10",
        depth: 1,
        label: "3. Distributive Justice",
    },
    FlatEntry {
        bekker: "1131b25",
        depth: 1,
        label: "4. Corrective Justice",
    },
    FlatEntry {
        bekker: "1132b21",
        depth: 1,
        label: "5. Reciprocity and Money",
    },
    FlatEntry {
        bekker: "1134a17",
        depth: 1,
        label: "6. Political Justice",
    },
    FlatEntry {
        bekker: "1134b18",
        depth: 1,
        label: "7. Natural and Legal Justice",
    },
    FlatEntry {
        bekker: "1135a15",
        depth: 1,
        label: "8. Acting Unjustly and Being Unjust",
    },
    FlatEntry {
        bekker: "1136a10",
        depth: 1,
        label: "9. Can One Willingly Suffer Injustice?",
    },
    FlatEntry {
        bekker: "1137a31",
        depth: 1,
        label: "10. Equity",
    },
    FlatEntry {
        bekker: "1138a4",
        depth: 1,
        label: "11. Can One Wrong Oneself?",
    },
    FlatEntry {
        bekker: "1138b18",
        depth: 0,
        label: "Book VI",
    },
    FlatEntry {
        bekker: "1138b18",
        depth: 1,
        label: "1. Correct Reason and the Two Rational Parts",
    },
    FlatEntry {
        bekker: "1138b35",
        depth: 1,
        label: "2. Truth, Desire and Decision",
    },
    FlatEntry {
        bekker: "1139b14",
        depth: 1,
        label: "3. Knowledge",
    },
    FlatEntry {
        bekker: "1140a1",
        depth: 1,
        label: "4. Craft",
    },
    FlatEntry {
        bekker: "1140a24",
        depth: 1,
        label: "5. Practical Wisdom",
    },
    FlatEntry {
        bekker: "1140b31",
        depth: 1,
        label: "6. Intellect Grasps the Principles",
    },
    FlatEntry {
        bekker: "1141a9",
        depth: 1,
        label: "7. Wisdom",
    },
    FlatEntry {
        bekker: "1141b23",
        depth: 1,
        label: "8. Practical Wisdom and Politics",
    },
    FlatEntry {
        bekker: "1142a31",
        depth: 1,
        label: "9. Good Deliberation",
    },
    FlatEntry {
        bekker: "1142b34",
        depth: 1,
        label: "10. Understanding",
    },
    FlatEntry {
        bekker: "1143a19",
        depth: 1,
        label: "11. Judgment, and the Perception of Particulars",
    },
    FlatEntry {
        bekker: "1143b18",
        depth: 1,
        label: "12. What Use Are Wisdom and Practical Wisdom?",
    },
    FlatEntry {
        bekker: "1144b1",
        depth: 1,
        label: "13. Practical Wisdom and Full Virtue",
    },
    FlatEntry {
        bekker: "1145a15",
        depth: 0,
        label: "Book VII",
    },
    FlatEntry {
        bekker: "1145a15",
        depth: 1,
        label: "1. Self-Control, Its Lack, and the Common Opinions",
    },
    FlatEntry {
        bekker: "1145b21",
        depth: 1,
        label: "2. The Puzzles, and Socrates' Denial",
    },
    FlatEntry {
        bekker: "1146b8",
        depth: 1,
        label: "3. In What Sense One Acts against Knowledge",
    },
    FlatEntry {
        bekker: "1147b20",
        depth: 1,
        label: "4. Lack of Self-Control, Unqualified and Qualified",
    },
    FlatEntry {
        bekker: "1148b15",
        depth: 1,
        label: "5. Beastly and Diseased States",
    },
    FlatEntry {
        bekker: "1149a24",
        depth: 1,
        label: "6. Giving Way to Spirit Is Less Shameful",
    },
    FlatEntry {
        bekker: "1150a9",
        depth: 1,
        label: "7. Endurance and Softness",
    },
    FlatEntry {
        bekker: "1150b29",
        depth: 1,
        label: "8. The Self-Indulgent Have No Regret",
    },
    FlatEntry {
        bekker: "1151a29",
        depth: 1,
        label: "9. Self-Control and Obstinacy",
    },
    FlatEntry {
        bekker: "1152a6",
        depth: 1,
        label: "10. Practical Wisdom Excludes Lack of Self-Control",
    },
    FlatEntry {
        bekker: "1152b1",
        depth: 1,
        label: "11. Three Views against Pleasure",
    },
    FlatEntry {
        bekker: "1152b25",
        depth: 1,
        label: "12. The Arguments against Pleasure Answered",
    },
    FlatEntry {
        bekker: "1153b1",
        depth: 1,
        label: "13. Pleasure and the Highest Good",
    },
    FlatEntry {
        bekker: "1154a8",
        depth: 1,
        label: "14. Bodily Pleasures",
    },
    FlatEntry {
        bekker: "1155a3",
        depth: 0,
        label: "Book VIII",
    },
    FlatEntry {
        bekker: "1155a3",
        depth: 1,
        label: "1. Friendship Is Necessary and Fine",
    },
    FlatEntry {
        bekker: "1155b17",
        depth: 1,
        label: "2. What Is Lovable",
    },
    FlatEntry {
        bekker: "1156a6",
        depth: 1,
        label: "3. Three Kinds: Utility, Pleasure, Virtue",
    },
    FlatEntry {
        bekker: "1156b33",
        depth: 1,
        label: "4. The Lesser Kinds Compared with the Complete",
    },
    FlatEntry {
        bekker: "1157b5",
        depth: 1,
        label: "5. Friendship as State and as Activity",
    },
    FlatEntry {
        bekker: "1158a1",
        depth: 1,
        label: "6. Having Many Friends, and Friends in Power",
    },
    FlatEntry {
        bekker: "1158b11",
        depth: 1,
        label: "7. Friendship between Unequals",
    },
    FlatEntry {
        bekker: "1159a12",
        depth: 1,
        label: "8. Loving Matters More than Being Loved",
    },
    FlatEntry {
        bekker: "1159b25",
        depth: 1,
        label: "9. Friendship, Justice and Community",
    },
    FlatEntry {
        bekker: "1160a31",
        depth: 1,
        label: "10. Constitutions and Their Likenesses in the Household",
    },
    FlatEntry {
        bekker: "1161a10",
        depth: 1,
        label: "11. Friendship and Justice under Each Constitution",
    },
    FlatEntry {
        bekker: "1161b11",
        depth: 1,
        label: "12. Friendship among Kin",
    },
    FlatEntry {
        bekker: "1162a34",
        depth: 1,
        label: "13. Complaints between Equals",
    },
    FlatEntry {
        bekker: "1163a24",
        depth: 1,
        label: "14. Complaints between Unequals",
    },
    FlatEntry {
        bekker: "1163b32",
        depth: 0,
        label: "Book IX",
    },
    FlatEntry {
        bekker: "1163b32",
        depth: 1,
        label: "1. Fixing a Fair Return",
    },
    FlatEntry {
        bekker: "1164b22",
        depth: 1,
        label: "2. Conflicting Claims",
    },
    FlatEntry {
        bekker: "1165a36",
        depth: 1,
        label: "3. When Friendships Should End",
    },
    FlatEntry {
        bekker: "1166a1",
        depth: 1,
        label: "4. The Friend as Another Self",
    },
    FlatEntry {
        bekker: "1166b30",
        depth: 1,
        label: "5. Goodwill",
    },
    FlatEntry {
        bekker: "1167a22",
        depth: 1,
        label: "6. Concord",
    },
    FlatEntry {
        bekker: "1167b17",
        depth: 1,
        label: "7. Why Benefactors Love More than Those They Benefit",
    },
    FlatEntry {
        bekker: "1168a28",
        depth: 1,
        label: "8. Self-Love",
    },
    FlatEntry {
        bekker: "1169b3",
        depth: 1,
        label: "9. Why the Happy Person Needs Friends",
    },
    FlatEntry {
        bekker: "1170b20",
        depth: 1,
        label: "10. How Many Friends",
    },
    FlatEntry {
        bekker: "1171a21",
        depth: 1,
        label: "11. Friends in Good Fortune and Bad",
    },
    FlatEntry {
        bekker: "1171b29",
        depth: 1,
        label: "12. Living Together",
    },
    FlatEntry {
        bekker: "1172a19",
        depth: 0,
        label: "Book X",
    },
    FlatEntry {
        bekker: "1172a19",
        depth: 1,
        label: "1. Why Pleasure Must Be Discussed",
    },
    FlatEntry {
        bekker: "1172b9",
        depth: 1,
        label: "2. Eudoxus: Pleasure as the Good",
    },
    FlatEntry {
        bekker: "1173a13",
        depth: 1,
        label: "3. Pleasure Is Not a Process",
    },
    FlatEntry {
        bekker: "1174a13",
        depth: 1,
        label: "4. Pleasure Completes the Activity",
    },
    FlatEntry {
        bekker: "1175a21",
        depth: 1,
        label: "5. Pleasures Differ in Kind",
    },
    FlatEntry {
        bekker: "1176a30",
        depth: 1,
        label: "6. Happiness Is Not Amusement",
    },
    FlatEntry {
        bekker: "1177a12",
        depth: 1,
        label: "7. The Contemplative Life",
    },
    FlatEntry {
        bekker: "1178a9",
        depth: 1,
        label: "8. The Life of the Other Virtues Comes Second",
    },
    FlatEntry {
        bekker: "1179a33",
        depth: 1,
        label: "9. From Ethics to Lawgiving",
    },
];

pub fn flat_toc_entries() -> Vec<crate::FlatTocEntry> {
    TOC.iter()
        .enumerate()
        .map(|(i, e)| (i, Some(e.bekker.to_string()), e.depth, e.label, None))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapters_per_book() -> Vec<usize> {
        let mut counts = Vec::new();
        for e in TOC {
            if e.depth == 0 {
                counts.push(0);
            } else {
                *counts.last_mut().expect("a chapter precedes its book") += 1;
            }
        }
        counts
    }

    #[test]
    fn has_the_traditional_chapters() {
        assert_eq!(chapters_per_book(), [13, 9, 12, 9, 11, 13, 14, 14, 12, 9]);
    }

    #[test]
    fn chapters_are_numbered_from_one_in_each_book() {
        let mut expected = 0;
        for e in TOC {
            if e.depth == 0 {
                expected = 0;
                continue;
            }
            expected += 1;
            assert!(
                e.label.starts_with(&format!("{expected}. ")),
                "{} should be chapter {expected}",
                e.label
            );
        }
    }

    #[test]
    fn a_book_opens_where_its_first_chapter_opens() {
        for (i, e) in TOC.iter().enumerate() {
            if e.depth == 0 {
                assert_eq!(e.bekker, TOC[i + 1].bekker, "{}", e.label);
            }
        }
    }

    #[test]
    fn labels_are_unique() {
        let mut labels: Vec<&str> = TOC.iter().map(|e| e.label).collect();
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(labels.len(), TOC.len());
    }
}
