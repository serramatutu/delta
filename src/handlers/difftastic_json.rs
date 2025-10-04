// See https://github.com/Wilfred/difftastic
// This module implements handling of `difft --display json` output. It is used
// by `handlers/external_diff.rs`.
//
// For the JSON reference, see:
// https://github.com/Wilfred/difftastic/blob/master/src/display/json.rs
use serde::Deserialize;
use crate::handlers::external_diff;

// {
//   "chunks": [
//     [
//       {
//         "lhs": {
//           "line_number": 0,
//           "changes": [
//             {
//               "start": 0,
//               "end": 5,
//               "content": "abcde",
//               "highlight": "normal"
//             }
//           ]
//         },
//         "rhs": {
//           "line_number": 0,
//           "changes": [
//             {
//               "start": 0,
//               "end": 5,
//               "content": "aaaaa",
//               "highlight": "normal"
//             }
//           ]
//         }
//       }
//     ]
//   ],
//   "language": "Text",
//   "path": "b.txt",
//   "status": "changed"
// }

#[derive(Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
enum DifftasticStatus {
    Unchanged,
    Changed,
    Created,
    Deleted,
}

#[derive(Deserialize, PartialEq, Debug)]
struct DifftasticDiff {
    chunks: Vec<Vec<DifftasticLineDiff>>,
    language: String,
    path: String,
    status: DifftasticStatus,
}

#[derive(Deserialize, PartialEq, Debug)]
struct DifftasticLineDiff {
    lhs: DifftasticLineChanges,
    rhs: DifftasticLineChanges,
}

#[derive(Deserialize, PartialEq, Debug)]
struct DifftasticLineChanges {
    line_number: u32,
    changes: Vec<DifftasticChange>,
}

#[derive(Deserialize, PartialEq, Debug)]
struct DifftasticChange {
    start: u32,
    end: u32,
    content: String,
    // highlight is technically an enum, but that's ignored and we don't really 
    // care about it
    highlight: String, 
}

impl Into<external_diff::Diff> for DifftasticDiff {
    fn into(self) -> external_diff::Diff {
        external_diff::Diff {
            kind: self.status.into(),
        }
    }
}

impl Into<external_diff::ChangeKind> for DifftasticStatus {
    fn into(self) -> external_diff::ChangeKind {
        match self {
            DifftasticStatus::Unchanged => external_diff::ChangeKind::Unchanged,
            DifftasticStatus::Changed => external_diff::ChangeKind::Changed,
            DifftasticStatus::Created => external_diff::ChangeKind::Created,
            DifftasticStatus::Deleted => external_diff::ChangeKind::Deleted,
        }
    }
}

pub fn parse_line(line: &str) -> Option<external_diff::Diff> {
    serde_json::from_str::<DifftasticDiff>(line).ok().map(|dc| dc.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialize() {
        let line = r#"{"chunks":[[{"lhs":{"line_number":0,"changes":[{"start":0,"end":5,"content":"abcde","highlight":"normal"}]},"rhs":{"line_number":0,"changes":[{"start":0,"end":5,"content":"aaaaa","highlight":"normal"}]}}]],"language":"Text","path":"b.txt","status":"changed"}"#;
        let diff: DifftasticDiff = serde_json::from_str(line).unwrap();
        assert_eq!(
            diff,
            DifftasticDiff {
                chunks: vec![vec![DifftasticLineDiff {
                    lhs: DifftasticLineChanges {
                        line_number: 0,
                        changes: vec![DifftasticChange {
                            start: 0,
                            end: 5,
                            content: "abcde".to_string(),
                            highlight: DifftasticHighlight::Normal,
                        }]
                    },
                    rhs: DifftasticLineChanges {
                        line_number: 0,
                        changes: vec![DifftasticChange {
                            start: 0,
                            end: 5,
                            content: "aaaaa".to_string(),
                            highlight: DifftasticHighlight::Normal,
                        }]
                    }
                }]],
                language: "Text".to_string(),
                path: "b.txt".to_string(),
                status: DifftasticStatus::Changed,
            }
        )
    }
}
