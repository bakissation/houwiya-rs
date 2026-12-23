// Writes the vector files from the cases below. Run it after a change here: node export.mjs
//
// Every `expect` is written by hand. The keys are checked against whole numbers (BigInt) before a file
// is written. Where the npm package answers something else, its answer is recorded in `npm`.
// Every number is made up.
import { writeFileSync } from 'node:fs';
import * as npm from '@bakissation/houwiya';
import { answer, same } from './check.mjs';

const NIF_LENGTH = 'NIF must be 15 to 20 digits';
const NIS_LENGTH = 'NIS must be 15 digits (or 18 for a secondary establishment)';
const NIN_LENGTH = 'NIN must be 18 digits';
const NIN_KEY = 'Invalid NIN key';
const NSS_LENGTH = 'Social security number must be 12 digits';
const NSS_KEY = 'Invalid social security number key';
const RC_FORMAT = 'Unrecognized RC format (expected an A/B (or أ/ب) marker and a number)';
const CNAS_LENGTH = 'CNAS employer number must be 10 digits';
const RIB_LENGTH = 'RIB must be 20 digits';
const RIB_KEY = 'Invalid RIB key (mod-97)';
const CCP_BRIDGE = 'A 20-digit CCP must start with 007 99999 (the interbank bridge prefix)';
const CCP_FORM = 'CCP must be an account + 2-digit key, or the 20-digit 007 99999 form';
const CCP_KEY = 'Invalid CCP key';
const IBAN_FORM = 'Algerian IBAN must be "DZ" + 22 digits (24 chars total)';
const IBAN_CHECKSUM = 'Invalid IBAN checksum (mod-97)';

const LRM = '\u200e';
const RLM = '\u200f';
const ALM = '\u061c';
const NBSP = '\u00a0';
const BOM = '\ufeff';
// Embeddings and overrides with their end, then isolates with theirs.
const BIDI = ['\u202a', '\u202b', '\u202c', '\u202d', '\u202e', '\u2066', '\u2067', '\u2068', '\u2069'];

// Typed from the decrees, not from the tables under test.
const WILAYAS = [
  // Décret 84-79 of 3 April 1984.
  ['01', 'Adrar'], ['02', 'Chlef'], ['03', 'Laghouat'], ['04', 'Oum El Bouaghi'],
  ['05', 'Batna'], ['06', 'Béjaïa'], ['07', 'Biskra'], ['08', 'Béchar'],
  ['09', 'Blida'], ['10', 'Bouira'], ['11', 'Tamanrasset'], ['12', 'Tébessa'],
  ['13', 'Tlemcen'], ['14', 'Tiaret'], ['15', 'Tizi Ouzou'], ['16', 'Alger'],
  ['17', 'Djelfa'], ['18', 'Jijel'], ['19', 'Sétif'], ['20', 'Saïda'],
  ['21', 'Skikda'], ['22', 'Sidi Bel Abbès'], ['23', 'Annaba'], ['24', 'Guelma'],
  ['25', 'Constantine'], ['26', 'Médéa'], ['27', 'Mostaganem'], ['28', "M'Sila"],
  ['29', 'Mascara'], ['30', 'Ouargla'], ['31', 'Oran'], ['32', 'El Bayadh'],
  ['33', 'Illizi'], ['34', 'Bordj Bou Arréridj'], ['35', 'Boumerdès'], ['36', 'El Tarf'],
  ['37', 'Tindouf'], ['38', 'Tissemsilt'], ['39', 'El Oued'], ['40', 'Khenchela'],
  ['41', 'Souk Ahras'], ['42', 'Tipaza'], ['43', 'Mila'], ['44', 'Aïn Defla'],
  ['45', 'Naâma'], ['46', 'Aïn Témouchent'], ['47', 'Ghardaïa'], ['48', 'Relizane'],
  // Décret présidentiel 21-117 of 22 March 2021.
  ['49', 'Timimoun'], ['50', 'Bordj Badji Mokhtar'], ['51', 'Ouled Djellal'], ['52', 'Béni Abbès'],
  ['53', 'In Salah'], ['54', 'In Guezzam'], ['55', 'Touggourt'], ['56', 'Djanet'],
  ['57', "El M'Ghaier"], ['58', 'El Meniaa'],
  // Décret présidentiel 26-206 of 25 May 2026.
  ['59', 'Aflou'], ['60', 'Barika'], ['61', 'El Kantara'], ['62', 'Bir El Ater'],
  ['63', 'El Aricha'], ['64', 'Ksar Chellala'], ['65', 'Aïn Ouessara'], ['66', 'Messaad'],
  ['67', 'Ksar El Boukhari'], ['68', 'Bou Saâda'], ['69', 'El Abiodh Sidi Cheikh'],
];

const wilaya = (code) => ({ code, name: new Map(WILAYAS).get(code) });
const ALGER = wilaya('16');

/** `rest` is the parts, or the error and then the parts that are read all the same. */
const reader = (fn) => (text, normalized, ...rest) => {
  const error = typeof rest[0] === 'string' ? { error: rest.shift() } : {};
  return { fn, args: { text }, expect: { normalized, ...error, ...rest[0] } };
};
const nif = reader('parseNif');
const nis = reader('parseNis');
const nin = reader('parseNin');
const nss = reader('parseNss');
const rc = reader('parseRc');
const cnas = reader('parseCnasEmployer');
const rib = reader('parseRib');
const ccp = reader('parseCcp');
const iban = reader('parseIban');
const computed = (value) => (/^\d\d$/.test(value) ? { value } : { error: value });
const ribKey = (agency, account, value) => ({ fn: 'computeRibKey', args: { agency, account }, expect: computed(value) });
const ccpKey = (account, value) => ({ fn: 'computeCcpKey', args: { account }, expect: computed(value) });
const ninKey = (first16, value) => ({ fn: 'computeNinKey', args: { first16 }, expect: computed(value) });
const nssKey = (first10, value) => ({ fn: 'computeNssKey', args: { first10 }, expect: value === null ? { value } : computed(value) });
const lookup = (code, value) => ({ fn: 'lookupWilaya', args: { code }, expect: { value } });
const format = (fn) => (text, value) => ({ fn, args: { text }, expect: { value } });
const formatRib = format('formatRib');
const formatIban = format('formatIban');

const NIF = '100020003000407';
const NIS = '000016101010101';
const NIS_PARTS = { wilaya: ALGER, communeCode: '10' };
const MAN = '100019999000420109';
const MAN_PARTS = {
  sex: 'male', indications: '10', birthYearDigits: '001', communeCode: '9999', actNumber: '00042', registerSeries: '01', key: '09',
};
const WOMAN = '119859999001230005';
const WOMAN_PARTS = {
  sex: 'female', indications: '11', birthYearDigits: '985', communeCode: '9999', actNumber: '00123', registerSeries: '00', key: '05',
};
const INSURED = '900000000180';
const INSURED_PARTS = { number: '9000000001', key: '80', birthYearDigits: '90' };
const COMPANY = { entityType: 'morale', year: 2024, sequence: '9000001' };
const PERSON = { entityType: 'physique', year: 2020, sequence: '9000001' };
const EMPLOYER = { wilaya: ALGER, sequence: '90000001' };
const RIB = '99900042100020003078';
const RIB_PARTS = { bank: '999', agency: '00042', account: '1000200030', key: '78' };
const CCP_PARTS = { account: '9000000001', ccpKey: '21', ribKey: '61' };
const RIP = '00799999900000000161';
const IBAN = `DZ95${RIB}`;
const IBAN_PARTS = { country: 'DZ', checkDigits: '95', rib: RIB };

const files = {
  business: [
    // The tests of the npm package, with other numbers.
    nif(NIF, NIF, { core: NIF }),
    nif(`${NIF}00042`, `${NIF}00042`, { core: NIF, extension: '00042' }),
    nif('10002000300040', '10002000300040', NIF_LENGTH),
    nis(NIS, NIS, NIS_PARTS),
    nis(`${NIS}042`, `${NIS}042`, { ...NIS_PARTS, secondarySuffix: '042' }),
    nis('00001610101010', '00001610101010', NIS_LENGTH),
    rc('24B9000001', '24B9000001', COMPANY),
    rc('20A9000001 00/16', '20A9000001 00/16', { ...PERSON, wilaya: ALGER }),
    rc('٢٤ب٩٠٠٠٠٠١', '24B9000001', COMPANY),
    rc('hello', 'HELLO', RC_FORMAT),
    cnas('1690000001', '1690000001', EMPLOYER),
    cnas('169000001', '169000001', CNAS_LENGTH),
    // Lengths at their edges.
    nif(`${NIF}1`, `${NIF}1`, { core: NIF, extension: '1' }),
    nif(`${NIF}000421`, `${NIF}000421`, NIF_LENGTH),
    nif('', '', NIF_LENGTH),
    nis(`${NIS}0`, `${NIS}0`, NIS_LENGTH),
    nis(`${NIS}04`, `${NIS}04`, NIS_LENGTH),
    nis(`${NIS}0421`, `${NIS}0421`, NIS_LENGTH),
    cnas('16900000011', '16900000011', CNAS_LENGTH),
    cnas('', '', CNAS_LENGTH),
    // Digits, spaces and signs of other scripts.
    nif('000016000000042', '000016000000042', { core: '000016000000042' }),
    nif('1000 2000 3000 407', NIF, { core: NIF }),
    nif(`${BOM}1000${NBSP}2000\u202f3000\t407\n`, NIF, { core: NIF }),
    nif('١٠٠٠٢٠٠٠٣٠٠٠٤٠٧', NIF, { core: NIF }),
    nif('۱۰۰۰۲۰۰۰۳۰۰۰۴۰۷', NIF, { core: NIF }),
    nif(`${NIF}\u0085`, `${NIF}\u0085`, NIF_LENGTH),
    nif('１０００２０００３０００４０７', '１０００２０００３０００４０７', NIF_LENGTH),
    nif('1000-2000-3000-407', NIF, { core: NIF }),
    nif('1000.2000.3000.407/00042', `${NIF}00042`, { core: NIF, extension: '00042' }),
    nif('./-', '', NIF_LENGTH),
    nif('1000_2000_3000_407', '1000_2000_3000_407', NIF_LENGTH),
    nif(`NIF ${NIF}`, `NIF${NIF}`, NIF_LENGTH),
    nis('0000 16 10 1010101', NIS, NIS_PARTS),
    nis('٠٠٠٠١٦١٠١٠١٠١٠١', NIS, NIS_PARTS),
    nis('000099101010101', '000099101010101', { communeCode: '10' }),
    nis('0000.1610.1010101', NIS, NIS_PARTS),
    nis('0000 - 16/10 - 1010101 - 042', `${NIS}042`, { ...NIS_PARTS, secondarySuffix: '042' }),
    cnas('16.900.000.01', '1690000001', EMPLOYER),
    cnas(`N° ${RLM}١٦ ٩٠٠ ٠٠٠ ٠١`, '1690000001', EMPLOYER),
    cnas('9990000001', '9990000001', { sequence: '90000001' }),
    // Direction marks.
    nif(`${LRM}${NIF}`, NIF, { core: NIF }),
    nif(`${RLM}${NIF}${RLM}`, NIF, { core: NIF }),
    nif(`${ALM}${NIF}`, NIF, { core: NIF }),
    nis(`${RLM}${NIS}`, NIS, NIS_PARTS),
    rc(`${RLM}24B9000001`, '24B9000001', COMPANY),
    rc(`24${LRM}B${LRM}9000001`, '24B9000001', COMPANY),
    ...BIDI.map((mark) => nif(`${mark}1000${mark}20003000407`, NIF, { core: NIF })),
    rc('\u202b24 B 9000001\u202c \u206716/00\u2069', '24 B 9000001 16/00', { ...COMPANY, wilaya: ALGER }),
    // The year first, as today.
    rc('24b9000001', '24B9000001', COMPANY),
    rc(' 24  B\t9000001 ', '24 B 9000001', COMPANY),
    rc('24-B-9000001', '24-B-9000001', COMPANY),
    rc('24.B.900.0001', '24.B.900.0001', COMPANY),
    rc('24 أ 9000001', '24 A 9000001', { ...COMPANY, entityType: 'physique' }),
    rc('24 إ 9000001', '24 A 9000001', { ...COMPANY, entityType: 'physique' }),
    rc('24 آ 9000001', '24 A 9000001', { ...COMPANY, entityType: 'physique' }),
    rc('24 ا 9000001', '24 A 9000001', { ...COMPANY, entityType: 'physique' }),
    rc('24 ٱ 9000001', '24 A 9000001', { ...COMPANY, entityType: 'physique' }),
    rc('24 ا\u0654 9000001', '24 A 9000001', { ...COMPANY, entityType: 'physique' }),
    rc('24 بـ 9000001', '24 B 9000001', COMPANY),
    rc('24B901', '24B901', { ...COMPANY, sequence: '901' }),
    rc('24B90', '24B90', RC_FORMAT, { entityType: 'morale' }),
    rc('24B9000001BIS', '24B9000001BIS', COMPANY),
    // The year in full.
    rc('2024 B 9000001', '2024 B 9000001', COMPANY),
    rc('2024B9000001', '2024B9000001', COMPANY),
    rc('2020/A/9000001', '2020/A/9000001', PERSON),
    rc('٢٠٢٤ ب ٩٠٠٠٠٠١', '2024 B 9000001', COMPANY),
    rc('2024-B-9000001-16/00', '2024-B-9000001-16/00', { ...COMPANY, wilaya: ALGER }),
    rc('16/00-2024B9000001', '16/00-2024B9000001', { ...COMPANY, wilaya: ALGER }),
    rc('1990B9000001', '1990B9000001', { ...COMPANY, year: 1990 }),
    rc('2099B9000001', '2099B9000001', { ...COMPANY, year: 2099 }),
    rc('2024B901', '2024B901', { ...COMPANY, sequence: '901' }),
    // Before two digits it is the number of the older layout.
    rc('2024B24', '2024B24', { ...COMPANY, sequence: '2024' }),
    // The year last.
    rc('9000001B24', '9000001B24', COMPANY),
    rc('9000001 ب 24', '9000001 B 24', COMPANY),
    rc('9000001/A/20', '9000001/A/20', PERSON),
    rc('900B24', '900B24', RC_FORMAT, { entityType: 'morale' }),
    rc('9001B24', '9001B24', { ...COMPANY, sequence: '9001' }),
    // In full it is read when the wilaya stands elsewhere. Without it, 2016 may be 2020 in the wilaya 16.
    rc('16/00-9000001B2024', '16/00-9000001B2024', { ...COMPANY, wilaya: ALGER }),
    rc('9000001 ب 2024 - 16/00', '9000001 B 2024 - 16/00', { ...COMPANY, wilaya: ALGER }),
    rc('9000001/B/2024/16', '9000001/B/2024/16', { ...COMPANY, wilaya: ALGER }),
    rc('16-9000001B2016', '16-9000001B2016', { ...COMPANY, year: 2016, wilaya: ALGER }),
    rc('16/00-9000001B1990', '16/00-9000001B1990', { ...COMPANY, year: 1990, wilaya: ALGER }),
    rc('16/00-9000001B1989', '16/00-9000001B1989', { entityType: 'morale', sequence: '9000001', wilaya: ALGER }),
    rc('9000001B2024', '9000001B2024', { entityType: 'morale', sequence: '9000001' }),
    rc('9000001B2016', '9000001B2016', { entityType: 'morale', sequence: '9000001' }),
    rc('9000001B2024 00/99', '9000001B2024 00/99', { entityType: 'morale', sequence: '9000001' }),
    // Words in front.
    rc('RC N° 24B9000001', 'RC N° 24B9000001', COMPANY),
    rc('RC N° 2024 B 9000001', 'RC N° 2024 B 9000001', COMPANY),
    rc('RC N° 16/00-9000001B24', 'RC N° 16/00-9000001B24', { ...COMPANY, wilaya: ALGER }),
    rc('سجل رقم 24 ب 9000001', 'سجل رقم 24 B 9000001', COMPANY),
    // No year.
    rc('B 9000001', 'B 9000001', { entityType: 'morale', sequence: '9000001' }),
    rc('9000001 A', '9000001 A', { entityType: 'physique', sequence: '9000001' }),
    rc('A 9000001 B', 'A 9000001 B', { entityType: 'morale', sequence: '9000001' }),
    rc('B 900', 'B 900', RC_FORMAT, { entityType: 'morale' }),
    // The wilaya and its branch, on either side.
    rc('24B9000001-16/00', '24B9000001-16/00', { ...COMPANY, wilaya: ALGER }),
    rc('24 B 9000001 - 00 / 16', '24 B 9000001 - 00 / 16', { ...COMPANY, wilaya: ALGER }),
    rc('24B9000001 05/16', '24B9000001 05/16', { ...COMPANY, wilaya: ALGER }),
    rc('24B9000001/16', '24B9000001/16', { ...COMPANY, wilaya: ALGER }),
    rc('24B9000001/00/16', '24B9000001/00/16', { ...COMPANY, wilaya: ALGER }),
    rc('24B9000001 00/99', '24B9000001 00/99', COMPANY),
    rc('16/00-24B9000001', '16/00-24B9000001', { ...COMPANY, wilaya: ALGER }),
    rc('16/00-9000001B24', '16/00-9000001B24', { ...COMPANY, wilaya: ALGER }),
    rc('١٦/٠٠ - ٩٠٠٠٠٠١ ب ٢٤', '16/00 - 9000001 B 24', { ...COMPANY, wilaya: ALGER }),
    rc('16/05-9000001B24', '16/05-9000001B24', { ...COMPANY, wilaya: ALGER }),
    rc('16/9000001B24', '16/9000001B24', { ...COMPANY, wilaya: ALGER }),
    rc('16/00/9000001/B/24', '16/00/9000001/B/24', { ...COMPANY, wilaya: ALGER }),
    rc('RC 16/00-9000001', 'RC 16/00-9000001', RC_FORMAT, { sequence: '9000001', wilaya: ALGER }),
    // The code alone, set off by a slash or a hyphen.
    rc('24B9000001-16', '24B9000001-16', { ...COMPANY, wilaya: ALGER }),
    rc('24 B 9000001 - 16', '24 B 9000001 - 16', { ...COMPANY, wilaya: ALGER }),
    rc('24B9000001-00-16', '24B9000001-00-16', { ...COMPANY, wilaya: ALGER }),
    rc('24B9000001 16-00', '24B9000001 16-00', { ...COMPANY, wilaya: ALGER }),
    rc('16-24B9000001', '16-24B9000001', { ...COMPANY, wilaya: ALGER }),
    rc('16/24B9000001', '16/24B9000001', { ...COMPANY, wilaya: ALGER }),
    rc('16-9000001B24', '16-9000001B24', { ...COMPANY, wilaya: ALGER }),
    rc('16-00-9000001-B-24', '16-00-9000001-B-24', { ...COMPANY, wilaya: ALGER }),
    rc('9000001B24-16', '9000001B24-16', { ...COMPANY, wilaya: ALGER }),
    rc('9000001B24/16', '9000001B24/16', { ...COMPANY, wilaya: ALGER }),
    rc('9000001B24/00/16', '9000001B24/00/16', { ...COMPANY, wilaya: ALGER }),
    rc('9000001 B 24 - 16/00', '9000001 B 24 - 16/00', { ...COMPANY, wilaya: ALGER }),
    rc('B 9000001-16', 'B 9000001-16', { entityType: 'morale', sequence: '9000001', wilaya: ALGER }),
    // Beside the letter two digits are the year.
    rc('16/00B9000001', '16/00B9000001', { ...COMPANY, year: 2000, wilaya: ALGER }),
    rc('9000001B16/00', '9000001B16/00', { ...COMPANY, year: 2016 }),
    // So they are when the letter comes first or last.
    rc('B24/9000001', 'B24/9000001', COMPANY),
    rc('B24/0900001', 'B24/0900001', { ...COMPANY, sequence: '0900001' }),
    rc('A 20-9000001', 'A 20-9000001', PERSON),
    rc('ب ٢٤ / ٩٠٠٠٠٠١', 'B 24 / 9000001', COMPANY),
    rc('RC N° B 24/900 0001', 'RC N° B 24/900 0001', COMPANY),
    rc('B.24.9000001', 'B.24.9000001', COMPANY),
    rc('B 2024/9000001', 'B 2024/9000001', COMPANY),
    rc('B 1989/9000001', 'B 1989/9000001', { entityType: 'morale', sequence: '19899000001' }),
    rc('B24/901', 'B24/901', { ...COMPANY, sequence: '901' }),
    rc('B24/9000001-16/00', 'B24/9000001-16/00', { ...COMPANY, wilaya: ALGER }),
    rc('B 24-9000001 00/16', 'B 24-9000001 00/16', { ...COMPANY, wilaya: ALGER }),
    rc('16/00-B24/9000001', '16/00-B24/9000001', { ...COMPANY, wilaya: ALGER }),
    rc('9000001/24B', '9000001/24B', COMPANY),
    rc('9000001-24-B 16/00', '9000001-24-B 16/00', { ...COMPANY, wilaya: ALGER }),
    rc('16/00-9000001/2024 B', '16/00-9000001/2024 B', { ...COMPANY, wilaya: ALGER }),
    // Two codes are the wilaya and its branch, beside the letter too.
    rc('B 16/00-9000001', 'B 16/00-9000001', { entityType: 'morale', sequence: '9000001', wilaya: ALGER }),
    rc('9000001-00/16 B', '9000001-00/16 B', { entityType: 'morale', sequence: '9000001', wilaya: ALGER }),
    // One more code behind the branch.
    rc('24B9000001-16/00/01', '24B9000001-16/00/01', { ...COMPANY, wilaya: ALGER }),
    rc('24B9000001 - 00 / 16 / 01', '24B9000001 - 00 / 16 / 01', { ...COMPANY, wilaya: ALGER }),
    rc('16/00/01-9000001B24', '16/00/01-9000001B24', { ...COMPANY, wilaya: ALGER }),
    // Dots set a code off from a number in one piece.
    rc('24.B.9000001.16.00', '24.B.9000001.16.00', { ...COMPANY, wilaya: ALGER }),
    rc('24.B.9000001.16', '24.B.9000001.16', { ...COMPANY, wilaya: ALGER }),
    rc('24.B.9000001.16.00.01', '24.B.9000001.16.00.01', { ...COMPANY, wilaya: ALGER }),
    rc('16.00.9000001.B.24', '16.00.9000001.B.24', { ...COMPANY, wilaya: ALGER }),
    rc('24.B.90.000.01', '24.B.90.000.01', COMPANY),
    // A short number.
    rc('24B9001/16', '24B9001/16', { ...COMPANY, sequence: '9001', wilaya: ALGER }),
    rc('24B901-16', '24B901-16', { ...COMPANY, sequence: '901', wilaya: ALGER }),
    rc('24B9001-16/00', '24B9001-16/00', { ...COMPANY, sequence: '9001', wilaya: ALGER }),
    rc('16/00/9001/B/24', '16/00/9001/B/24', { ...COMPANY, sequence: '9001', wilaya: ALGER }),
    rc('16/9001B24', '16/9001B24', { ...COMPANY, sequence: '9001', wilaya: ALGER }),
    rc('24B 900 0001/16', '24B 900 0001/16', { ...COMPANY, wilaya: ALGER }),
    // One that could be a year.
    rc('24B2001/16', '24B2001/16', { ...COMPANY, sequence: '2001', wilaya: ALGER }),
    rc('16/00/2001/B/24', '16/00/2001/B/24', { ...COMPANY, sequence: '2001', wilaya: ALGER }),
    // Two digits behind a space may be the end of the number.
    rc('24B9000001 16', '24B9000001 16', { ...COMPANY, sequence: '900000116' }),
    // So may digits behind a hyphen that are no code.
    rc('24B9000001-99', '24B9000001-99', { ...COMPANY, sequence: '900000199' }),
    rc('24-B-900-0001', '24-B-900-0001', COMPANY),
    rc('24B9000001/99', '24B9000001/99', COMPANY),
    // Slashes and hyphens that set off no wilaya.
    rc('24B9000001 du 12/05/2024', '24B9000001 DU 12/05/2024', COMPANY),
    rc('24B9000001 du 12-05-2024', '24B9000001 DU 12-05-2024', COMPANY),
    rc('24B9000001 du 2024-05-12', '24B9000001 DU 2024-05-12', COMPANY),
    rc('24B9000001 du 05/2024', '24B9000001 DU 05/2024', COMPANY),
    rc('24B9000001 du 12.05.2024', '24B9000001 DU 12.05.2024', COMPANY),
    rc('24B9000001 tel 0999-12-34-56', '24B9000001 TEL 0999-12-34-56', COMPANY),
    // The first code found stays.
    rc('24B9000001-16 du 12-05', '24B9000001-16 DU 12-05', { ...COMPANY, wilaya: ALGER }),
    rc('24/B/1690001', '24/B/1690001', { ...COMPANY, sequence: '1690001' }),
    // The register dates from 1990.
    rc('90B9000001', '90B9000001', { ...COMPANY, year: 1990 }),
    rc('99B9000001', '99B9000001', { ...COMPANY, year: 1999 }),
    rc('9000001B99', '9000001B99', { ...COMPANY, year: 1999 }),
    rc('89B9000001', '89B9000001', { ...COMPANY, year: 2089 }),
    rc('00B9000001', '00B9000001', { ...COMPANY, year: 2000 }),
    // A letter inside a word is not the marker.
    rc('ABC9000001', 'ABC9000001', RC_FORMAT, { sequence: '9000001' }),
    rc('ALGER 9000001', 'ALGER 9000001', RC_FORMAT, { sequence: '9000001' }),
    rc('سجل تجاري 9000001', 'سجل تجAري 9000001', RC_FORMAT, { sequence: '9000001' }),
    rc('24C9000001', '24C9000001', RC_FORMAT, { sequence: '9000001' }),
    rc('9000001', '9000001', RC_FORMAT, { sequence: '9000001' }),
    rc('', '', RC_FORMAT),
  ],
  person: [
    // The tests of the npm package, with other numbers.
    nin(WOMAN, WOMAN, WOMAN_PARTS),
    nin(MAN, MAN, MAN_PARTS),
    nin('٢٢٢', '222', NIN_LENGTH),
    nin('١١٩٨٥٩٩٩٩٠٠١٢٣٠٠٠٥', WOMAN, WOMAN_PARTS),
    // One key fits. With 13 the 18 digits pass Luhn as well, but a key starts with 0.
    nin('119909999001230005', '119909999001230005', { ...WOMAN_PARTS, birthYearDigits: '990' }),
    ...['00', '07', '13', '50', '99'].map((key) =>
      nin(`1199099990012300${key}`, `1199099990012300${key}`, NIN_KEY, { ...WOMAN_PARTS, birthYearDigits: '990', key })),
    // Two digits swapped, one digit off.
    nin('100019999000240109', '100019999000240109', NIN_KEY, { ...MAN_PARTS, actNumber: '00024' }),
    nin('100019999000430109', '100019999000430109', NIN_KEY, { ...MAN_PARTS, actNumber: '00043' }),
    // Other indications tell no sex, and the rule of their key is not known: 07 would be due after 12.
    ...['07', '09'].map((key) =>
      nin(`120019999000420${key.padStart(3, '1')}`, `120019999000420${key.padStart(3, '1')}`, { ...MAN_PARTS, sex: undefined, indications: '12', key })),
    nin(`01${MAN.slice(2)}`, `01${MAN.slice(2)}`, { ...MAN_PARTS, sex: undefined, indications: '01' }),
    // Form.
    nin('10 001 9999 00042 01 09', MAN, MAN_PARTS),
    nin(`${RLM}${MAN}${ALM}`, MAN, MAN_PARTS),
    nin(`${LRM}${MAN}`, MAN, MAN_PARTS),
    nin(MAN.slice(1), MAN.slice(1), NIN_LENGTH),
    nin(`${MAN}0`, `${MAN}0`, NIN_LENGTH),
    nin(`${MAN.slice(0, 17)}X`, `${MAN.slice(0, 17)}X`, NIN_LENGTH),
    nin('10-001-9999-00042-01-09', MAN, MAN_PARTS),
    nin('10.001.9999/00042.01/09', MAN, MAN_PARTS),
    nin('', '', NIN_LENGTH),
    ninKey('1000199990004201', '09'),
    ninKey('1100099990000000', '01'),
    ninKey('10 001 9999 00042 ٠١', '09'),
    ninKey('100019999000420', NIN_LENGTH),
    ninKey(MAN, NIN_LENGTH),
    ninKey('100019999000420X', NIN_LENGTH),
    ninKey('', NIN_LENGTH),
    // The social security number.
    nss(INSURED, INSURED, INSURED_PARTS),
    nss('90 0000 0001 80', INSURED, INSURED_PARTS),
    nss(`${RLM}٩٠٠٠٠٠٠٠٠١٨٠`, INSURED, INSURED_PARTS),
    nss('90.00000001/80', INSURED, INSURED_PARTS),
    nss('851234567826', '851234567826', { number: '8512345678', key: '26', birthYearDigits: '85' }),
    ...['81', '08', '00'].map((key) =>
      nss(`9000000001${key}`, `9000000001${key}`, NSS_KEY, { ...INSURED_PARTS, key })),
    // The key falls to 09 at a sum of 90 and to 00 at 99. Above, no key is refused.
    nss('999990900009', '999990900009', { number: '9999909000', key: '09', birthYearDigits: '99' }),
    nss('999990900000', '999990900000', NSS_KEY, { number: '9999909000', key: '00', birthYearDigits: '99' }),
    nss('999090909000', '999090909000', { number: '9990909090', key: '00', birthYearDigits: '99' }),
    nss('999090909001', '999090909001', NSS_KEY, { number: '9990909090', key: '01', birthYearDigits: '99' }),
    ...['00', '42'].map((key) =>
      nss(`9999999999${key}`, `9999999999${key}`, { number: '9999999999', key, birthYearDigits: '99' })),
    nss(INSURED.slice(1), INSURED.slice(1), NSS_LENGTH),
    nss(`${INSURED}0`, `${INSURED}0`, NSS_LENGTH),
    nss('NON ASSURE', 'NONASSURE', NSS_LENGTH),
    nss('N° 900000000180', 'N°900000000180', NSS_LENGTH),
    nss('', '', NSS_LENGTH),
    nssKey('9000000001', '80'),
    nssKey('0000000000', '99'),
    nssKey('90 0000 0001', '80'),
    nssKey('9990909090', '00'),
    nssKey('9999999999', null),
    nssKey('900000001', NSS_LENGTH),
    nssKey('90000000018', NSS_LENGTH),
    nssKey('900000000X', NSS_LENGTH),
  ],
  banking: [
    // The tests of the npm package, with other numbers.
    rib(RIB, RIB, RIB_PARTS),
    rib('99900042100020003079', '99900042100020003079', RIB_KEY, { ...RIB_PARTS, key: '79' }),
    rib('90001', '90001', RIB_LENGTH),
    ccp('900000000121', '900000000121', { ...CCP_PARTS, givenKey: 'ccp', bridged: false, rib: RIP }),
    ccp(RIP, RIP, { ...CCP_PARTS, givenKey: 'rib', bridged: true, rib: RIP }),
    ccp(RIB, RIB, CCP_BRIDGE),
    iban(IBAN, IBAN, IBAN_PARTS),
    iban(`DZ00${RIB}`, `DZ00${RIB}`, IBAN_CHECKSUM, { ...IBAN_PARTS, checkDigits: '00' }),
    iban('DZ95 9990 0042 1000 2000 3078', IBAN, IBAN_PARTS),
    // The bank plays no part in the key of a RIB.
    ...['000', '007', '997', '998'].map((bank) => rib(bank + RIB.slice(3), bank + RIB.slice(3), { ...RIB_PARTS, bank })),
    // Between them a RIB of zeros, whose key is 97.
    rib(`${'0'.repeat(18)}97`, `${'0'.repeat(18)}97`, { bank: '000', agency: '00000', account: '0000000000', key: '97' }),
    rib('0'.repeat(20), '0'.repeat(20), RIB_KEY, { bank: '000', agency: '00000', account: '0000000000', key: '00' }),
    rib('99900042900000006197', '99900042900000006197', { ...RIB_PARTS, account: '9000000061', key: '97' }),
    rib('99900042900000006100', '99900042900000006100', RIB_KEY, { ...RIB_PARTS, account: '9000000061', key: '00' }),
    rib('RIB : 999-00042-1000200030/78', RIB, RIB_PARTS),
    rib(`${RLM}٩٩٩ ٠٠٠٤٢ ١٠٠٠٢٠٠٠٣٠ ٧٨`, RIB, RIB_PARTS),
    rib(RIB.slice(1), RIB.slice(1), RIB_LENGTH),
    rib(`${RIB}0`, `${RIB}0`, RIB_LENGTH),
    rib('', '', RIB_LENGTH),
    ribKey('00042', '1000200030', '78'),
    ribKey('42', '1000200030', '78'),
    ribKey('99999', '9000000001', '61'),
    ribKey('00042', '9000000061', '97'),
    ribKey('0', '0', '97'),
    ribKey(' 000 42', `${LRM}١٠٠٠٢٠٠٠٣٠`, '78'),
    ribKey('1234567', '1', RIB_LENGTH),
    ribKey('1', '12345678901', RIB_LENGTH),
    ribKey('', '1', RIB_LENGTH),
    ribKey('1', '', RIB_LENGTH),
    ribKey('000-42', '1000.200/030', '78'),
    ribKey('-', '1', RIB_LENGTH),
    ribKey('00B42', '1', RIB_LENGTH),
    // A bare CCP has either key, the 20-digit form has the RIB key only.
    ccp('9000000001 61', '900000000161', { ...CCP_PARTS, givenKey: 'rib', bridged: false, rib: RIP }),
    ccp('9000000001/61', '900000000161', { ...CCP_PARTS, givenKey: 'rib', bridged: false, rib: RIP }),
    ccp('9000000001 62', '900000000162', CCP_KEY, { ...CCP_PARTS, bridged: false }),
    ccp('007 99999 9000000001 21', '00799999900000000121', CCP_KEY, { ...CCP_PARTS, bridged: true }),
    ccp('CCP 9000000001 clé 21', '900000000121', { ...CCP_PARTS, givenKey: 'ccp', bridged: false, rib: RIP }),
    ccp(`${RLM}٩٠٠٠٠٠٠٠٠١/٢١`, '900000000121', { ...CCP_PARTS, givenKey: 'ccp', bridged: false, rib: RIP }),
    ccp('9876543210 65', '987654321065', {
      account: '9876543210', ccpKey: '65', ribKey: '82', givenKey: 'ccp', bridged: false, rib: '00799999987654321082',
    }),
    ccp('900000001 12', '90000000112', {
      account: '0900000001', ccpKey: '12', ribKey: '53', givenKey: 'ccp', bridged: false, rib: '00799999090000000153',
    }),
    ccp('9000000001-21', '900000000121', { ...CCP_PARTS, givenKey: 'ccp', bridged: false, rib: RIP }),
    ccp('007.99999.9000000001/61', RIP, { ...CCP_PARTS, givenKey: 'rib', bridged: true, rib: RIP }),
    // The shortest and the longest.
    ccp('123', '123', CCP_KEY, { account: '0000000001', ccpKey: '04', ribKey: '09', bridged: false }),
    ccp('12', '12', CCP_FORM),
    ccp('9000000001021', '9000000001021', CCP_FORM),
    ccp(RIP.slice(1), RIP.slice(1), CCP_FORM),
    ccp(`${RIP}0`, `${RIP}0`, CCP_FORM),
    ccp('', '', CCP_FORM),
    ccp('00799998900000000161', '00799998900000000161', CCP_BRIDGE),
    // An account of zeros, whose keys are 00 and 97.
    ccp('0000000000 00', '000000000000', CCP_FORM),
    ccp('000', '000', CCP_FORM),
    ccp('0 97', '097', CCP_FORM),
    ccp('00799999000000000097', '00799999000000000097', CCP_FORM),
    ccp('00799999000000000000', '00799999000000000000', CCP_FORM),
    // One digit at each place: the weights are 4 to 13 from the right.
    ...Array.from({ length: 10 }, (_, i) => ccpKey(`1${'0'.repeat(i)}`, String(i + 4).padStart(2, '0'))),
    ccpKey('9999999999', '65'),
    ccpKey('0', '00'),
    ccpKey(' ٩٠٠٠ ٠٠٠ ٠٠١', '21'),
    ccpKey('', CCP_FORM),
    ccpKey('12345678901', CCP_FORM),
    ccpKey('900.000/000-1', '21'),
    ccpKey('9000x1', CCP_FORM),
    // An IBAN is not told that its RIB has a wrong key.
    iban('DZ4199900042100020003080', 'DZ4199900042100020003080', { ...IBAN_PARTS, checkDigits: '41', rib: '99900042100020003080' }),
    iban('dz95 9990 0042 1000 2000 3078', IBAN, IBAN_PARTS),
    iban(`${LRM}DZ٩٥ ٩٩٩٠ ٠٠٤٢ ١٠٠٠ ٢٠٠٠ ٣٠٧٨`, IBAN, IBAN_PARTS),
    // 97, 98 and 02 leave the same remainder as 00, 01 and 99.
    ...[['947', '97', '00'], ['921', '98', '01'], ['992', '02', '99']].flatMap(([bank, right, wrong]) => {
      const bban = `${bank}00042900000000183`;
      return [
        iban(`DZ${right}${bban}`, `DZ${right}${bban}`, { country: 'DZ', checkDigits: right, rib: bban }),
        iban(`DZ${wrong}${bban}`, `DZ${wrong}${bban}`, IBAN_CHECKSUM, { country: 'DZ', checkDigits: wrong, rib: bban }),
      ];
    }),
    iban(`FR95${RIB}`, `FR95${RIB}`, IBAN_FORM),
    iban(IBAN.slice(0, -1), IBAN.slice(0, -1), IBAN_FORM),
    iban(`${IBAN}0`, `${IBAN}0`, IBAN_FORM),
    iban('DZ95-9990-0042-1000-2000-3078', IBAN, IBAN_PARTS),
    iban('dz95.99900042/1000200030.78', IBAN, IBAN_PARTS),
    iban(`\u2066${IBAN}\u2069`, IBAN, IBAN_PARTS),
    iban(`IBAN ${IBAN}`, `IBAN${IBAN}`, IBAN_FORM),
    iban('', '', IBAN_FORM),
  ],
  wilaya: [
    ...WILAYAS.map(([code]) => lookup(code, wilaya(code))),
    ...['00', '70', '99', '1', '016', '', ' 16', '١٦', 'constructor'].map((code) => lookup(code, null)),
  ],
  format: [
    // The tests of the npm package, with other numbers.
    formatRib(RIB, '999 00042 1000200030 78'),
    formatRib('90001', '90001'),
    formatIban(IBAN, 'DZ95 9990 0042 1000 2000 3078'),
    formatIban('dz95 99900042', 'DZ95 9990 0042'),
    // A wrong key is printed as well, a text that is no RIB gives its digits.
    formatRib('999-00042-1000200030-11', '999 00042 1000200030 11'),
    formatRib(`${RLM}٩٩٩٠٠٠٤٢١٠٠٠٢٠٠٠٣٠٧٨`, '999 00042 1000200030 78'),
    formatRib('RIB n° 12', '12'),
    formatRib('', ''),
    formatIban('dz95 9990 0042 1000 2000 307', 'DZ95 9990 0042 1000 2000 307'),
    formatIban(`${RLM}dz٩٥${NBSP}٩`, 'DZ95 9'),
    formatIban('DZ95-9990.0042/1000 2000 3078', 'DZ95 9990 0042 1000 2000 3078'),
    formatIban('abcdefghi', 'ABCD EFGH I'),
    formatIban('DZ😀00021', 'DZ😀0 0021'),
    formatIban('', ''),
  ],
};

// The keys, from whole numbers.
const twoDigits = (n) => String(n).padStart(2, '0');
const dueRibKey = (agencyAndAccount) => twoDigits(97n - (BigInt(agencyAndAccount) * 100n) % 97n);
const dueCcpKey = (account) =>
  twoDigits([13, 12, 11, 10, 9, 8, 7, 6, 5, 4].reduce((sum, weight, i) => sum + weight * Number(account[i]), 0) % 100);

// The one digit that brings the Luhn sum of the 18 to a multiple of 10, by trying them all.
const passesLuhn = (number) =>
  [...number].reverse().reduce((sum, digit, i) => sum + (i % 2 ? [0, 2, 4, 6, 8, 1, 3, 5, 7, 9][digit] : Number(digit)), 0) % 10 === 0;
const dueNinKey = (first16) => ['00', '01', '02', '03', '04', '05', '06', '07', '08', '09'].find((key) => passesLuhn(first16 + key));
const dueNssKey = (first10) => {
  const key = 99 - [2, 1, 2, 1, 2, 1, 2, 1, 2, 1].reduce((sum, weight, i) => sum + weight * Number(first10[i]), 0);
  return key < 0 ? null : twoDigits(key);
};

/** Whether the keys and the error of an expected answer are the ones due. */
function isRight({ fn, args, expect: { normalized, error, value, ...parts } }) {
  switch (fn) {
    case 'parseNin':
      return !parts.key || (error === NIN_KEY) === (/^1[01]/.test(normalized) && parts.key !== dueNinKey(normalized.slice(0, 16)));
    case 'parseNss': {
      const due = parts.number && dueNssKey(parts.number);
      return !due || (error === NSS_KEY) === (parts.key !== due);
    }
    case 'computeNinKey':
      return !value || !/^\d+$/.test(args.first16) || value === dueNinKey(args.first16);
    case 'computeNssKey':
      return value === undefined || !/^\d+$/.test(args.first10) || value === dueNssKey(args.first10);
    case 'parseRib':
      return !parts.key || (error === RIB_KEY) === (parts.key !== dueRibKey(parts.agency + parts.account));
    case 'parseCcp': {
      if (!parts.account) return error !== CCP_KEY;
      const ribKey = dueRibKey(`99999${parts.account}`);
      const ccpKey = dueCcpKey(parts.account);
      const given = normalized.slice(-2);
      const kind = !parts.bridged && given === ccpKey ? 'ccp' : given === ribKey ? 'rib' : undefined;
      const wrong = kind === undefined;
      return parts.ribKey === ribKey && parts.ccpKey === ccpKey && parts.givenKey === kind && (error === CCP_KEY) === wrong
        && parts.rib === (wrong ? undefined : `00799999${parts.account}${ribKey}`);
    }
    case 'parseIban': {
      if (!parts.rib) return error !== IBAN_CHECKSUM;
      const divides = BigInt(`${parts.rib}1335${parts.checkDigits}`) % 97n === 1n;
      return (error === IBAN_CHECKSUM) !== (divides && parts.checkDigits >= '02' && parts.checkDigits <= '98');
    }
    case 'computeRibKey':
      return !value || !/^\d+$/.test(args.agency)
        || value === dueRibKey(args.agency.padStart(5, '0') + args.account.padStart(10, '0'));
    case 'computeCcpKey':
      return !value || !/^\d+$/.test(args.account) || value === dueCcpKey(args.account.padStart(10, '0'));
    default:
      return true;
  }
}

// Spaces and marks nobody can see in a diff are written as escapes.
const visible = (json) =>
  json.replace(/[\u0085\u00a0\u061c\u0640\u0653-\u0655\u2000-\u200f\u2028-\u202f\u2066-\u2069\ufeff]/g, (c) =>
    `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`);

for (const [name, list] of Object.entries(files)) {
  const cases = JSON.parse(JSON.stringify(list));
  for (const vector of cases) {
    if (!isRight(vector)) throw new Error(`${name}: a key is wrong in ${JSON.stringify(vector)}`);
    const got = answer(npm, vector);
    if (!same(got, vector.expect)) vector.npm = got;
  }
  const keys = cases.map(({ fn, args }) => JSON.stringify([fn, args]));
  const twice = keys.find((key, i) => keys.indexOf(key) !== i);
  if (twice) throw new Error(`${name}: given twice: ${twice}`);

  const lines = cases.map((vector) => `    ${visible(JSON.stringify(vector))}`).join(',\n');
  writeFileSync(new URL(`${name}.json`, import.meta.url), `{\n  "cases": [\n${lines}\n  ]\n}\n`);
}
