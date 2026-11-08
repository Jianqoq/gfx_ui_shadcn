"""Semantic checks for the independent currency oracle, including precision and plural operands."""
import unittest
from decimal import Decimal, localcontext
from generate_cldr_currency import Currencies, currency_policy
from generate_cldr_number_options import FormatError, numeric

class CurrencyOracleTests(unittest.TestCase):
    def test_currency_digits_and_authored_fraction_limits(self):
        self.assertEqual(currency_policy({"currency":"USD"},2)[3],(2,2))
        self.assertEqual(currency_policy({"currency":"JPY"},0)[3],(0,0))
        self.assertEqual(currency_policy({"currency":"KWD"},3)[3],(3,3))
        self.assertEqual(currency_policy({"currency":"KWD","maximumFractionDigits":1},3)[3],(1,1))
        self.assertEqual(currency_policy({"currency":"JPY","minimumFractionDigits":4},0)[3],(4,4))
    def test_significant_precision_is_not_rounded_again_to_currency_digits(self):
        options={"currency":"USD","minimumSignificantDigits":1,"maximumSignificantDigits":3,"minimumFractionDigits":101}
        with localcontext() as context:
            context.prec=1000
            self.assertEqual(numeric(Decimal("12.345"),currency_policy(options,2),options)[0],"12.3")
    def test_currency_increment_retains_currency_default_fraction_places(self):
        options={"currency":"USD","roundingIncrement":5}
        with localcontext() as context:
            context.prec=1000
            self.assertEqual(numeric(Decimal("12.345"),currency_policy(options,2),options)[0],"12.35")
    def test_invalid_currency_codes_and_required_currency_are_distinct(self):
        with self.assertRaisesRegex(FormatError,"TypeError"):currency_policy({},2)
        for code in ["","US","USDD","éUR","US1"]:
            with self.assertRaisesRegex(FormatError,"RangeError"):currency_policy({"currency":code},2)
        self.assertEqual(currency_policy({"currency":"usd"},2)[3],(2,2))
    def test_plural_selection_uses_visible_fraction_digits(self):
        data=Currencies.__new__(Currencies)
        data.rules={"en":[("one","i = 1 and v = 0"),("other","")],"root":[("other","")]}
        self.assertEqual(data.category("1",["en"]),"one")
        for text in ["1.0","1.00","2"]:
            self.assertEqual(data.category(text,["en"]),"other")
        self.assertEqual(data.category(None,["en"]),"other")
    def test_plural_modulo_handles_maximum_finite_magnitude_without_context_loss(self):
        data=Currencies.__new__(Currencies)
        data.rules={"test":[("one","v = 0 and i % 10 = 1 and i % 100 != 11"),("other","")],"root":[("other","")]}
        self.assertEqual(data.category("1"+"0"*307+"1",["test"]),"one")
        self.assertEqual(data.category("1"+"0"*306+"11",["test"]),"other")
        self.assertEqual(data.category("21.0",["test"]),"other")
if __name__=="__main__":unittest.main()
