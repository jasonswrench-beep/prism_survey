# Measure Groups, Filters and Search

Agreed with Jason on 2026-12-10. This note extends the Prism Survey Specification for the measure library. Build the structure and the search now; the measures are tagged later, after the source audit of the measures workbook is finished.

## 1. Groups

There are 18 groups. Each group has a stable id, which the code and data use, and a display name, which can change without breaking anything.

| # | Id | Display name | Covers |
|---|----|--------------|--------|
| 1 | mental-health | Mental health and clinical symptoms | Symptoms, disorders, distress, trauma, clinical screening |
| 2 | substance-use | Substance use and addictive behaviors | Alcohol, drugs, tobacco, gambling, behavioral addictions |
| 3 | personality | Personality and individual differences | Traits, temperament, self-esteem, self-concept, dispositional tendencies |
| 4 | emotion-wellbeing | Emotion and well-being | Emotions, affect, life satisfaction, happiness, coping, resilience, loneliness, mindfulness |
| 5 | cognition-motivation | Cognition, beliefs and motivation | Thinking styles, attributions, general beliefs, goals, motivation, decision making, creativity |
| 6 | relationships-family | Relationships, family and parenting | Couples, marriage, attachment, friendship, parenting, family functioning |
| 7 | sexuality-gender | Sexuality and gender | Sexual attitudes and behavior, sexual health, gender roles, gender identity |
| 8 | health-physical | Health, illness and physical functioning | Health behaviors, quality of life, pain, physical functioning, patient experience, caregiving, sleep, exercise |
| 9 | social-attitudes-culture | Social attitudes, prejudice and culture | Intergroup attitudes, prejudice, stereotypes, stigma, values, acculturation, ethnic and cultural identity |
| 10 | politics-civic | Politics and civic life | Political attitudes and ideology, participation, trust in institutions, civic engagement |
| 11 | religion-spirituality | Religion and spirituality | Religious belief, practice, coping, spirituality |
| 12 | communication | Communication | Interpersonal, instructional, organizational, mass and nonverbal communication, listening, apprehension, argument |
| 13 | work-organizations | Work and organizations | Job attitudes, leadership, climate, careers, burnout at work, teams |
| 14 | education-learning | Education and learning | Students, teachers, academic attitudes and motivation, learning, classrooms |
| 15 | marketing-consumer | Marketing and consumer behavior | Brands, advertising, shopping, purchase decisions, service quality, loyalty |
| 16 | technology-media | Technology and media | AI, robots, automation, computers, internet, social media, online behavior |
| 17 | business-entrepreneurship | Business and entrepreneurship | Firm-level measures, strategy, innovation, ventures, international business |
| 18 | other | Other | Measures that fit none of groups 1 to 17 (for example, the UFO Belief Scale) |

## 2. Tagging rules

1. A measure can belong to as many of groups 1 to 17 as fit. It is stored once and listed under each of its groups.
2. Other is used only when none of groups 1 to 17 fits. A measure tagged Other has no other group.
3. There is no primary group.
4. Until tagging is done, a measure with no groups appears under a system list called "Not yet tagged". This list is not one of the 18 groups and is not the same as Other. It disappears from view when it is empty.
5. Tags are edited by hand in the measure record. Any model-suggested tags are optional suggestions that the user accepts or rejects; every part of tagging works without a model.

## 3. Filters

Filters sit beside the groups and the search bar. They combine with each other and with a group: values within one filter are joined by OR, and separate filters are joined by AND.

| Filter | Values | Where the value comes from |
|--------|--------|----------------------------|
| Who answers | Self-report; Other-report; Both | Test Type, normalized (the workbook holds variants that must be mapped to these three) |
| Population | Adults; Older adults; Adolescents; Children; College students; Couples; Parents and families; Patients; Employees; Managers and firms; Consumers; General | New Population field, multiple values allowed, tagged with the groups |
| Length | 1 to 9 items; 10 to 30 items; 31 or more items; Not recorded | Computed from Number of Items |
| Language | Values found in the data | Language |
| Collection | The source collection each record came from | The workbook sheet name |
| Verification | Verified; Not yet verified; Needs checking | Reference Status, mapped (Verified and Corrected count as Verified) |

## 4. Search bar

1. Searches measure name, abbreviation, purpose, authors and year.
2. Matching ignores case, accents, spaces and hyphens, so "PRCA24", "prca-24" and "PRCA 24" all find the PRCA-24 record.
3. An exact abbreviation match ranks first, then name matches, then author matches, then purpose matches.
4. Results update as the user types and work fully offline.
5. Each result shows the name, abbreviation, group labels, number of items, year and first author.
6. With no search text, the selected group lists its measures A to Z.
7. Each group shows its measure count. The count respects the search text and the active filters.
8. A search with no results offers to clear filters.

## 5. Data changes

Add two fields to each measure record, and two matching columns at the end of the measures workbook:

1. Groups: group ids separated by semicolons.
2. Population: population values separated by semicolons.

Test Type values are normalized to the three Who answers values during import. The original text is kept in the record's notes.

## 6. Out of scope for now

1. Filling in the Groups and Population columns for existing measures. This happens after the audit.
2. Subgroups within groups. They can be added later if a group grows past a few hundred measures and needs splitting.
