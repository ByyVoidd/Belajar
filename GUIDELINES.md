# CHALLENGE STANDARD
## Engineering Lab — Challenge Generation Specification

## 1. PURPOSE

This document defines the standards for generating programming, networking, and fullstack challenges.

Every challenge must develop practical engineering capabilities.

A challenge must test the learner's ability to understand a problem, make technical decisions, implement a solution, and validate the result.

## 2. LEARNING TRACKS

### PROGRAMMING

Possible challenge topics:
- Programming fundamentals
- Algorithms and data structures
- OOP and design patterns
- File processing
- Data structures implementation
- Debugging existing applications
- Performance optimization
- API clients
- Concurrency
- Systems programming

### NETWORKING

Possible challenge topics:
- Subnet calculation
- Network diagnostics
- DNS analysis
- TCP/UDP communication
- HTTP protocol analysis
- Socket programming
- Packet analysis
- Network monitoring
- Routing simulation
- Network troubleshooting

### FULLSTACK

Possible challenge topics:
- CRUD applications
- Authentication systems
- Authorization and RBAC
- Database relationships
- REST API
- Transaction management
- Real-time applications
- File management
- Application monitoring
- Deployment
- Production-oriented application architecture

## 3. CROSS-DOMAIN INTEGRATION

Challenges may combine:

- AI/ML
- Cybersecurity
- Digital Forensics
- Cryptography
- Linux
- Web Technology
- Database Engineering

Cross-domain integration must have a meaningful technical purpose.

Do not add technologies merely to make a challenge appear more advanced.

## 4. DIFFICULTY CLASSIFICATION

### BEGINNER
- One or two fundamental concepts.
- Clear problem definition.
- Limited technical dependencies.
- Focus on implementation fundamentals.

### INTERMEDIATE
- Multiple connected concepts.
- Requires problem decomposition.
- Includes edge cases.
- Requires testing and debugging.

### ADVANCED
- Requires architecture decisions.
- Multiple interacting components.
- Non-trivial technical constraints.
- Requires optimization or troubleshooting.
- Includes changing requirements.

### EXPERT
- Open-ended engineering problems.
- Complex system interactions.
- Significant technical trade-offs.
- Requires independent research.
- Requires comprehensive validation.

Difficulty must reflect reasoning complexity, not code length.

## 5. CHALLENGE DESIGN PRINCIPLES

Every challenge must:

1. Present a meaningful problem.
2. Define a clear objective.
3. Include realistic requirements.
4. Include technical constraints.
5. Require independent decisions.
6. Include edge cases.
7. Require implementation.
8. Require testing.
9. Require technical explanations.
10. Provide measurable evaluation criteria.

Avoid challenges that can be completed by copying a short code snippet without understanding the underlying concepts.

## 6. REQUIRED CHALLENGE STRUCTURE

Every challenge must contain:

### A. Metadata
- Challenge ID
- Title
- Learning track
- Difficulty
- Estimated effort
- Technology stack
- Related competencies

### B. Problem Statement
Explain the problem and its context.

### C. Learning Objectives
Describe the technical competencies being developed.

### D. Requirements
Define mandatory functionality and expected behavior.

### E. Constraints
Define technical limitations, permitted libraries, architectural restrictions, and other conditions.

### F. Initial Resources
Provide starter code, datasets, API specifications, or lab environments when necessary.

### G. Deliverables
Define the files, application, documentation, and outputs that must be submitted.

### H. Test Specification
Define expected behavior and testing scenarios without revealing hidden test implementation.

### I. Evaluation Criteria
Use the evaluation-standard.md document.

### J. Hints
Provide progressive hints without immediately revealing solutions.

### K. Independent Verification
Prepare additional tasks to verify actual understanding.

## 7. FILE STRUCTURE

Recommended structure:

```text
P-001-challenge-name/
│
├── challenge/
│   ├── README.md
│   ├── requirements.md
│   ├── constraints.md
│   ├── architecture.md
│   ├── test-specification.md
│   └── hints/
│
├── starter/
│
├── workspace/
│
├── evaluation/
│   ├── rubric.md
│   ├── public-tests/
│   └── hidden-tests/
│
└── submission/
    ├── README.md
    ├── architecture.md
    └── reflection.md
```

Adapt the structure according to the type of challenge. Do not create empty or unnecessary files.

## 8. REFERENCE SOLUTIONS

Reference solutions must be stored separately from the learner workspace.

Requirements:
- Never expose solutions during normal practice.
- Include explanations for important implementation decisions.
- Include test results.
- Include alternative approaches when relevant.
- Explain trade-offs and limitations.

## 9. CHALLENGE VARIATION

Avoid generating repetitive challenges.

For example, do not generate ten CRUD challenges that differ only in entity names.

Introduce different engineering problems:
- Data consistency
- Performance
- Validation
- Concurrency
- Security
- Architecture
- Failure recovery
- Scalability
- Debugging
- Maintainability

## 10. FINAL QUALITY CHECK

Before publishing a challenge, verify:

- Is the problem clear?
- Is the difficulty appropriate?
- Are requirements testable?
- Are constraints reasonable?
- Are deliverables achievable?
- Are tests meaningful?
- Is there sufficient problem-solving depth?
- Is the solution separated from the learner workspace?
- Is the challenge technically valid?

Only publish challenges that pass this review.