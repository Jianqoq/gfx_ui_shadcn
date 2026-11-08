"""Independent locale-prefix oracle semantics, using explicit language catalogs."""
import unittest
from generate_cldr_matching import match_request, split_request
class MatchingOracleTests(unittest.TestCase):
    def test_unicode_options_survive_while_other_extensions_do_not_select_data(self):
        self.assertEqual(split_request("en-Latn-QQ-t-de-u-nu-arab-x-widget"),
                         (["en","Latn","QQ"],"-u-nu-arab"))
        self.assertEqual(match_request("en-Latn-QQ-t-de-u-nu-arab-x-widget",{"en","fr"}),"en-u-nu-arab")
    def test_first_available_language_prefix_precedes_a_later_exact_language(self):
        self.assertEqual(match_request(["sr-Arab","fr-FR"],{"sr","fr-FR"}),"sr")
        self.assertEqual(match_request(["zh-Latn","de-DE"],{"zh","de-DE"}),"zh")
    def test_undefined_unknown_and_empty_preferences_have_no_language_match(self):
        for requests in [[],["und"],["und-Arab"],["zz-ZZ"]]:
            self.assertIsNone(match_request(requests,{"und","en"}))
        self.assertEqual(match_request(["abcde-US","de-DE"],{"de"}),"de")
    def test_supported_regions_and_variants_are_kept_before_truncation(self):
        available={"ca","ca-ES-valencia","fr","fr-CA"}
        self.assertEqual(match_request("ca-ES-valencia",available),"ca-ES-valencia")
        self.assertEqual(match_request("fr-CA",available),"fr-CA")
        self.assertEqual(match_request("fr-ZZ",available),"fr")
    def test_inherited_regions_keep_script_information_but_do_not_imply_all_regions(self):
        available={"en","en-US","zh","zh-TW","zh-Hant","zh-Hant-TW"}
        self.assertEqual(match_request("zh-TW-u-nu-arab",available),"zh-TW-u-nu-arab")
        self.assertEqual(match_request("zh-Hant-TW",available),"zh-Hant-TW")
        self.assertEqual(match_request("en-QQ",available),"en")
        self.assertEqual(match_request("zh-Latn",available),"zh")
if __name__=="__main__":unittest.main()
