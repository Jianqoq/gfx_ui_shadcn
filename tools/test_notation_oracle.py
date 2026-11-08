"""Independent notation semantics and CLDR pattern grammar."""
import unittest
from decimal import Decimal,localcontext
from generate_notation_tables import tokens,compile_pattern
from generate_cldr_notation import parts,zeros,policy,exponent_for,series_for
from generate_cldr_number_options import numeric,FormatError
from cldr_plurals import category
class NotationOracleTests(unittest.TestCase):
    def test_quoted_compact_literals_do_not_become_numeric_slots(self):
        self.assertEqual(tokens("0\u00a0Mio'.'"),((("Number",None),("Literal","\u00a0Mio.")),1))
        self.assertEqual(parts("0\u00a0Mio'.'"),("","0","\u00a0Mio'.'"))
        self.assertEqual(zeros("00\u00a0Mio'.'"),2)
        self.assertEqual(tokens("mille"),((("Literal","mille"),),0))
    def test_explicit_negative_patterns_retain_their_numeric_sign_slot(self):
        pattern=compile_pattern("elfu\u00a00;elfu\u00a0-0",None)
        self.assertEqual(pattern[1],(("Literal","elfu\u00a0"),("Minus",None),("Number",None)))
    def test_currency_symbol_fallback_keeps_short_compact_data(self):
        data={"decimalFormats-numberSystem-latn":{"short":{"decimalFormat":{"value":"short"}},"long":{"decimalFormat":{"value":"long"}}},"currencyFormats-numberSystem-latn":{}}
        self.assertEqual(series_for(data,"latn",{"style":"currency","compactDisplay":"long"})["value"],"short")
        self.assertEqual(series_for(data,"latn",{"style":"currency","currencyDisplay":"name","compactDisplay":"long"})["value"],"long")
    def test_engineering_exponents_use_floor_for_negative_magnitudes(self):
        self.assertEqual(exponent_for("engineering",-5,{}),-6)
        self.assertEqual(exponent_for("scientific",-5,{}),-5)
    def test_compact_defaults_combine_fraction_and_significant_precision(self):
        resolved,adapted=policy({"notation":"compact"},None)
        with localcontext() as context:
            context.prec=1000
            self.assertEqual(numeric(Decimal("12.345"),resolved,adapted)[0],"12")
            self.assertEqual(numeric(Decimal("1.2345"),resolved,adapted)[0],"1.2")
        with self.assertRaisesRegex(FormatError,"TypeError"):policy({"notation":"compact","roundingIncrement":5},None)
    def test_compact_plural_exponent_is_independent_from_visible_full_digits(self):
        rules=[("many","e != 0..5"),("other","")]
        self.assertEqual(category("1200000",rules,6),"many")
        self.assertEqual(category("1200000",rules,0),"other")
if __name__=="__main__":unittest.main()
