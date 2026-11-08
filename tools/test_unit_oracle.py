"""Unit semantics independently checked before generating native expected strings."""
import unittest
from decimal import Decimal,localcontext
from generate_cldr_number_options import numeric,resolve
from generate_cldr_units import SIMPLE
class UnitOracleTests(unittest.TestCase):
    def test_unit_percent_does_not_scale_and_uses_decimal_defaults(self):
        with localcontext() as context:
            context.prec=1000
            self.assertEqual(numeric(Decimal("0.12345"),resolve({"style":"unit","unit":"percent"}),{"style":"unit"})[0],"0.123")
            self.assertEqual(numeric(Decimal("0.12345"),resolve({"style":"percent"}),{"style":"percent"})[0],"12")
    def test_complete_sanctioned_inventory_preserves_case_and_hyphenated_singles(self):
        self.assertEqual(len(SIMPLE),45)
        self.assertIn("fluid-ounce",SIMPLE);self.assertIn("mile-scandinavian",SIMPLE)
        self.assertNotIn("Meter",SIMPLE);self.assertNotIn("square-meter",SIMPLE)
    def test_visible_fraction_digits_are_preserved_for_plural_operands(self):
        options={"style":"unit","minimumFractionDigits":2}
        with localcontext() as context:
            context.prec=1000
            self.assertEqual(numeric(Decimal("1"),resolve(options),options)[0],"1.00")
if __name__=="__main__":unittest.main()
