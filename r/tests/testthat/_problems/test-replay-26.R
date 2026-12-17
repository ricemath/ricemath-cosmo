# Extracted from test-replay.R:26

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathcosmo", path = "..")
attach(test_env, warn.conflicts = FALSE)

# prequel ----------------------------------------------------------------------
hex_to_double <- function(h) {
  bytes <- as.raw(strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L))
  readBin(rev(bytes), "double", endian = "little")
}
double_to_hex <- function(x) paste(rev(as.character(writeBin(x, raw(), endian = "little"))), collapse = "")
path <- Sys.getenv("RICEMATH_COSMO_RESULTS")
skip_if(path == "", "RICEMATH_COSMO_RESULTS is not set")

# test -------------------------------------------------------------------------
lines <- readLines(path)
end <- grep("^END ", lines)
expect_length(end, 1L)
rows <- strsplit(lines[grepl("^R\t", lines)], "\t", fixed = TRUE)
expect_equal(length(rows), as.integer(sub("END ", "", lines[end])))
bad <- character(0)
for (r in rows) {
    single <- r[2] == "f32"
    nums <- vapply(strsplit(r[5], ",", fixed = TRUE)[[1]], hex_to_double, numeric(1), USE.NAMES = FALSE)
    params <- nums[1:9]
    res <- if (r[3] == "model") {
      .Call(ricemathcosmo:::C_rm_model, params, single)
    } else {
      cosmo_call(r[3], params, nums[-(1:9)], single)
    }
    status <- bitwAnd(res$code, 255L)
    got_bits <- if (status == 0L) paste(vapply(res$values, double_to_hex, ""), collapse = ",") else "-"
    got_field <- if (status == 1L && nzchar(res$field)) res$field else "-"
    if (status != as.integer(r[6]) || got_bits != r[7] || got_field != r[8]) {
      bad <- c(bad, paste(r[3], r[4]))
    }
  }
