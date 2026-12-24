/* C99 test of the _propagate exports. Usage: propagate <uncertain_reference.tsv>.
 * Replays the reference table, then checks links, limits, errors and four threads. */
#include "propagate_common.h"

int main(int argc, char **argv)
{
    if (argc < 2) {
        printf("usage: propagate table.tsv\n");
        return 2;
    }
    replay(argv[1]);
    links_and_exact();
    limits();
    null_pointers();
    bad_values();
    threads();
    printf("%d checks, %s\n", checks, failed ? "FAILED" : "ok");
    return failed;
}
