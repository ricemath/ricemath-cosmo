package com.ricemath.cosmo.kotlin

import java.lang.reflect.InvocationTargetException
import java.nio.file.Files
import java.nio.file.Path

/** The tests of the Kotlin package. Run it with one name: coverage, replay, errors or page. */
object TestMain {
    private val wrapper: Class<*> = Class.forName("com.ricemath.cosmo.kotlin.CosmoKt")

    private fun require(condition: Boolean, message: String) {
        if (!condition) throw AssertionError(message)
    }

    private fun camel(name: String): String {
        val words = name.split("_")
        return words[0] + words.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
    }

    private fun real(value: String): Double = when (value) {
        "-" -> 0.0
        "nan" -> Double.NaN
        "inf" -> Double.POSITIVE_INFINITY
        "-inf" -> Double.NEGATIVE_INFINITY
        else -> value.toDouble()
    }

    private fun rows(file: String): List<List<String>> =
        Files.readAllLines(Path.of("tests/fixtures/$file"))
            .filter { !it.startsWith("#") && it.isNotBlank() }.drop(1).map { it.split("\t") }

    /** Calls the Kotlin function [name] by reflection, so that the wrapper itself is tested. */
    private fun call(name: String, model: Any, single: Boolean, vararg values: Double): Number {
        val types = arrayOf<Class<*>>(if (single) ParamsF32::class.java else Params::class.java) +
            Array(values.size) { if (single) Float::class.javaPrimitiveType!! else Double::class.javaPrimitiveType!! }
        val arguments: Array<Any> = Array(values.size + 1) { i ->
            if (i == 0) model else if (single) values[i - 1].toFloat() else values[i - 1]
        }
        try {
            return wrapper.getMethod(camel(name), *types).invoke(null, *arguments) as Number
        } catch (failure: InvocationTargetException) {
            throw failure.cause ?: failure
        }
    }

    private fun close(value: Double, oracle: Double, bound: Double, context: String) =
        require(value.isFinite() && Math.abs(value - oracle) <= bound, "$context: $value vs $oracle bound $bound")

    private fun models(single: Boolean): Map<String, Any> {
        val models = HashMap<String, Any>()
        val eps = Math.scalb(1.0, if (single) -23 else -52)
        for (r in rows(if (single) "models_f32.tsv" else "models.tsv")) {
            val kind = if (r[1] == "flat") 0 else 1
            val de = when (r[7]) { "lambda" -> 0; "w" -> 1; else -> 2 }
            val p: Any = if (single) {
                ParamsF32(real(r[2]).toFloat(), real(r[3]).toFloat(), real(r[4]).toFloat(), real(r[5]).toFloat(),
                    real(r[6]).toFloat(), real(r[8]).toFloat(), real(r[9]).toFloat(), kind, de)
            } else {
                Params(real(r[2]), real(r[3]), real(r[4]), real(r[5]), real(r[6]), real(r[8]), real(r[9]), kind, de)
            }
            try {
                val values = if (single) model(p as ParamsF32) else model(p as Params)
                require(r[17] == "-", "Bad model accepted: ${r[0]}")
                val v: DoubleArray
                if (values is ModelValues) {
                    v = doubleArrayOf(values.ogamma0, values.onu0, values.ode0, values.ok0)
                    require(values.flat == (kind == 0) && values.h0 == real(r[2]) && values.om0 == real(r[3]), r[0])
                } else {
                    val f = values as ModelValuesF32
                    v = doubleArrayOf(
                        f.ogamma0.toDouble(), f.onu0.toDouble(), f.ode0.toDouble(), f.ok0.toDouble())
                    require(f.flat == (kind == 0) && f.h0 == real(r[2]).toFloat() && f.om0 == real(r[3]).toFloat(), r[0])
                }
                for (i in 0 until 4) {
                    val scale = if (i < 2) real(r[10 + i]) else
                        1 + real(r[3]) + v[0] + v[1] + (if (i == 3) v[2] else 0.0)
                    close(v[i], real(r[10 + i]), real(r[14]) * eps * scale, r[0])
                }
                models[r[0]] = p
            } catch (ex: CosmoException) {
                require(r[17] != "-" && ex.kind == com.ricemath.cosmo.CosmoException.Kind.INVALID_INPUT &&
                    ex.field == r[17] && ex.reason.isNotBlank(), "${r[0]} $ex")
            }
        }
        return models
    }

    private fun replay(single: Boolean, seen: MutableSet<String>): Int {
        val suffix = if (single) "_f32" else ""
        val eps = Math.scalb(1.0, if (single) -23 else -52)
        val models = models(single)
        var count = 0
        for (file in listOf("values", "inverse")) {
            val inverse = file == "inverse"
            for (r in rows("$file$suffix.tsv")) {
                val oracle = r[if (inverse) 3 else 4]
                val bound = real(r[if (inverse) 6 else 7]) * eps * real(r[if (inverse) 5 else 6])
                var inputs = if (inverse || r[2] != "-") doubleArrayOf(real(r[2])) else doubleArrayOf()
                if (!inverse && r[3] != "-") inputs = doubleArrayOf(real(r[2]), real(r[3]))
                try {
                    val value = call(r[0], models.getValue(r[1]), single, *inputs).toDouble()
                    require(oracle != "-", "Expected NoValue: ${r[0]} ${r[1]}")
                    close(value, real(oracle), bound, "$file$suffix ${r[0]} ${r[1]}")
                    if (!inverse && r[8] != "-") {
                        close(value, real(r[8]), bound + Math.abs(real(r[8]) - real(oracle)), "scipy ${r[0]}")
                    }
                } catch (ex: CosmoException) {
                    require(oracle == "-" && ex.kind == com.ricemath.cosmo.CosmoException.Kind.NO_VALUE,
                        "Unexpected error ${r[0]} ${r[1]} $ex")
                }
                seen.add(camel(r[0]))
                count++
            }
        }
        return count
    }

    /** The C reference values of functions without oracle tables, compared bit for bit. */
    private fun reference(seen: MutableSet<String>): Int {
        var count = 0
        val file = System.getProperty("ricemath.reference", "target/kotlin/reference.tsv")
        for (row in Files.readAllLines(Path.of(file))) {
            val f = row.split("\t")
            val single = f[1] == "f32"
            val radiation = f[0].endsWith("horizon")
            val model: Any = if (single) {
                if (radiation) ParamsF32(67.5f, 0.31f, 0f, 2.725f, 3.046f, -1f, 0f, 0, 0) else flatParamsF32(70f, 0.3f)
            } else {
                if (radiation) Params(67.5, 0.31, 0.0, 2.725, 3.046, -1.0, 0.0, 0, 0) else flatParams(70.0, 0.3)
            }
            val input = when (f[0]) {
                "sound_horizon" -> doubleArrayOf(0.05, 1100.0)
                "particle_horizon" -> doubleArrayOf(1100.0)
                "comoving_volume_between" -> doubleArrayOf(0.5, 2.0)
                else -> doubleArrayOf(1.0)
            }
            val value = call(f[0], model, single, *input).toDouble()
            require(value.toRawBits() == f[2].toDouble().toRawBits(), "C and Kotlin bits differ: $row Kotlin=$value")
            seen.add(camel(f[0]))
            count++
        }
        require(count > 0, "No direct C reference rows")
        return count
    }

    private fun testReplay() {
        val seen = HashSet<String>()
        val rowsCount = replay(false, seen) + replay(true, seen)
        val bits = reference(seen)
        println("replay: $rowsCount forward and inverse rows and $bits C reference rows agree")
        val names = wrapper.methods.filter { m ->
            m.parameterTypes.size >= 2 && m.parameterTypes[0] == Params::class.java &&
                m.returnType == Double::class.javaPrimitiveType && m.name !in seen
        }.map { it.name }.toSortedSet()
        for (name in names) {
            println("no replay data: $name: the oracle tables and the C reference have no row for it")
        }
    }

    private fun tsvNames(): Set<String> =
        Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv")).filter { it.isNotBlank() }
            .map { it.substringBefore('\t') }.toSet()

    private fun javaName(c: String): String {
        var base = c.removePrefix("rm_cosmo_").replace(Regex("_f32(?=_u$|_propagate$|$)"), "")
        if (base.endsWith("_propagate")) return camel(base.removeSuffix("_propagate")) + "Propagate"
        if (base.endsWith("_u")) base = base.removeSuffix("_u")
        return camel(base.removePrefix("settings_"))
    }

    private fun headerNames(): List<String> {
        val names = sortedSetOf<String>()
        for (header in listOf("ricemath_cosmo.h", "ricemath_cosmo_uncertain.h")) {
            val text = Files.readString(Path.of("capi/include/$header"))
                .replace(Regex("(?s)/\\*.*?\\*/"), "").replace(Regex("//[^\n]*"), "")
            Regex("\\b(rm_cosmo_\\w+)\\s*\\(").findAll(text).forEach { names.add(it.groupValues[1]) }
        }
        return names.toList()
    }

    private fun testCoverage() {
        val names = headerNames()
        require(names.isNotEmpty(), "No C declarations found")
        val source = Files.readString(Path.of("kotlin/src/main/kotlin/com/ricemath/cosmo/kotlin/Cosmo.kt"))
        val listed = tsvNames()
        val missing = names.filter { !source.contains("JavaCosmo.${javaName(it)}(") && it !in listed }
        require(missing.isEmpty(), "No Kotlin call and no line in not-in-this-package.tsv: $missing")
        val stale = listed.filter { it !in names }
        require(stale.isEmpty(), "A line of not-in-this-package.tsv names no C function: $stale")
        println("coverage: ${names.size} C functions, each with a Kotlin call or a reason")
    }

    private fun testErrors() {
        val model = flatParams(h0 = 70.0, om0 = 0.3)
        val failure = try { comovingDistance(model, z = -1.0); null } catch (ex: CosmoException) { ex }
        require(failure != null && failure.kind == com.ricemath.cosmo.CosmoException.Kind.INVALID_INPUT &&
            failure.field == "z", "The error of a negative redshift: $failure")
        require(comovingDistance(model, z = 0.5) > 0.0, "A call after an error")
        val single = try { comovingDistance(flatParamsF32(70f, 0.3f), -1f); null } catch (ex: CosmoException) { ex }
        require(single != null && single.field == "z", "The error of a float call: $single")
        val bad = try { measured(1.0, -1.0); null } catch (ex: CosmoException) { ex }
        require(bad != null && bad.kind == com.ricemath.cosmo.CosmoException.Kind.BAD_STD_DEV, "Bad standard deviation")
        val estimate = comovingDistance(model, measured(0.5, 0.02)).toEstimate()
        require(estimate.value == comovingDistance(model, 0.5) && estimate.stdDev > 0.0, "The value of an uncertain call")
        val defaults = params(h0 = 70.0, om0 = 0.3)
        require(comovingDistance(defaults, 0.5) == comovingDistance(model, 0.5), "The default arguments of params")
        println("errors: error fields, recovery after an error and uncertain results agree")
    }

    private fun testPage() {
        val page = Files.readString(Path.of("kotlin/README.md"))
        require(!page.contains("package: in preparation"), "The page says that the package is in preparation")
        val missing = headerNames().map { it.removePrefix("rm_cosmo_") }.filter { !page.contains("`$it`") }
        require(missing.isEmpty(), "Not on the page: $missing")
        println("page: every C function is on the page")
    }

    @JvmStatic
    fun main(args: Array<String>) {
        when (args.singleOrNull()) {
            "coverage" -> testCoverage()
            "replay" -> testReplay()
            "errors" -> testErrors()
            "page" -> testPage()
            else -> throw IllegalArgumentException("Give one test name: coverage, replay, errors or page")
        }
    }
}
