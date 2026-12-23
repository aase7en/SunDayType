/* Synthetic native ABI smoke; no OS input registration or keyboard hooks. */
#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

extern char *sdt_convert(const char *, uint32_t);
extern char *sdt_decide_utf8(const uint8_t *, size_t, uint32_t, uint32_t);
extern char *sdt_predict_utf8(const uint8_t *, size_t, const uint8_t *, size_t,
                              uint32_t, uint32_t, uint32_t);
extern void sdt_free(char *);

static int check(char *actual, const char *expected) {
    int pass = actual && strcmp(actual, expected) == 0;
    sdt_free(actual);
    return pass;
}

int main(void) {
    unsigned passed = 0;
    const char *wrong = "l;ylfu";
    const char *prev = "สวัสดี";
    passed += check(sdt_convert(wrong, 0), "สวัสดี");
    passed += check(sdt_decide_utf8((const uint8_t *)wrong, strlen(wrong), 0, 2),
        "{\"version\":1,\"action\":\"correct_and_switch\",\"replacement\":\"สวัสดี\",\"desired_layout\":\"th\",\"confidence\":\"strong_lexical_match\",\"reason\":\"unique_dictionary_match\"}");
    passed += check(sdt_predict_utf8(NULL, 0, (const uint8_t *)prev, strlen(prev), 1, 1, 1),
        "{\"version\":1,\"predictions\":[{\"text\":\"ครับ\",\"layout\":\"th\",\"kind\":\"next_word\",\"basis\":\"curated_pair\"}]}");
    passed += (sdt_decide_utf8(NULL, 1, 0, 2) == NULL);
    passed += check(sdt_decide_utf8(NULL, 0, 0, 0),
        "{\"version\":1,\"action\":\"preserve\",\"replacement\":null,\"desired_layout\":null,\"confidence\":\"none\",\"reason\":\"context_blocked\"}");
    printf("native C ABI smoke: %u/5\n", passed);
    return passed == 5 ? 0 : 1;
}
