import { createRootEditorSubscription$, realmPlugin } from "@mdxeditor/editor";
import {
    $getSelection,
    $isRangeSelection,
    $isTextNode,
    COMMAND_PRIORITY_LOW,
    KEY_SPACE_COMMAND,
} from "lexical";

/** `word--word` directly before the caret: a double hyphen joining two words. */
const JOINED_BY_DOUBLE_HYPHEN = /[\p{L}\p{N}]--[\p{L}\p{N}]\S*$/u;

/**
 * Typing a space after `word--word` turns the `--` into an em dash. Only
 * between words, so `---` rules, `--flags` and list markers are left alone;
 * inline code is never touched.
 */
export const emDashPlugin = realmPlugin({
    init(realm) {
        realm.pub(createRootEditorSubscription$, (editor) =>
            editor.registerCommand(
                KEY_SPACE_COMMAND,
                () => {
                    const selection = $getSelection();
                    if (
                        !$isRangeSelection(selection) ||
                        !selection.isCollapsed()
                    )
                        return false;
                    const node = selection.anchor.getNode();
                    if (!$isTextNode(node) || node.hasFormat("code"))
                        return false;
                    const offset = selection.anchor.offset;
                    const before = node.getTextContent().slice(0, offset);
                    const match = JOINED_BY_DOUBLE_HYPHEN.exec(before);
                    if (!match) return false;
                    node.spliceText(match.index + 1, 2, "—").select(
                        offset - 1,
                        offset - 1,
                    );
                    // Unhandled, so the space itself is still typed.
                    return false;
                },
                COMMAND_PRIORITY_LOW,
            ),
        );
    },
});
