# Given the R page r/README.md, when its R examples run in order in one new environment,
# then each example runs without error. The install commands are sh blocks, so they are not
# read. A block that only shows calls with an undefined name (my_class) is left out.
# A missing page fails the test.

test_that("the R examples of the page run in order and the page exists", {
  path <- testthat::test_path("..", "..", "README.md")
  expect_true(file.exists(path), info = "r/README.md is missing")
  skip_if(!file.exists(path))
  lines <- readLines(path)
  blocks <- list()
  inside <- FALSE
  current <- character(0)
  for (line in lines) {
    if (!inside && line == "```r") {
      inside <- TRUE
      current <- character(0)
    } else if (inside && line == "```") {
      inside <- FALSE
      blocks[[length(blocks) + 1L]] <- current
    } else if (inside) {
      current <- c(current, line)
    }
  }
  calls_only <- vapply(blocks, function(b) any(grepl("my_class", b, fixed = TRUE)), logical(1))
  examples <- blocks[!calls_only]
  expect_gte(length(examples), 3L)
  env <- new.env(parent = globalenv())
  for (i in seq_along(examples)) {
    err <- tryCatch({
      eval(parse(text = examples[[i]]), envir = env)
      NULL
    }, error = function(e) conditionMessage(e))
    expect_null(err, info = paste("example", i, "of r/README.md"))
  }
})
