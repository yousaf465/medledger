// Searchable starter catalogue; entries used on slips remain in the clinic database.
export const commonConditions = [
  'Abdominal pain','Acid reflux','Allergic rhinitis','Anxiety symptoms','Back pain',
  'Common cold','Constipation','Cough','Diarrhoea','Dizziness','Dyspepsia',
  'Ear pain','Eye irritation','Fever','Food poisoning','Gastroenteritis',
  'Headache','Hypertension','Joint pain','Menstrual pain','Migraine',
  'Muscle pain','Nausea','Skin rash','Sore throat','Toothache',
  'Upper respiratory infection','Urinary symptoms','Vomiting',
];

export function conditionSuggestions(issues: any[] = []) {
  return [...new Set([...commonConditions, ...issues.map(r => r.condition).filter((v): v is string => typeof v === 'string' && !!v.trim())])]
    .sort((a, b) => a.localeCompare(b));
}
